//! A windowed WebView2 controller on Smooth's existing STA. All callbacks use
//! weak ownership or an instance ID so closing Home cancels pending work.
mod links;

use crate::win::{self, Ev};
use smooth_platform::util::hwnd;
use std::cell::{Cell, RefCell};
use std::io::Read;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use webview2_com::{self as wv, Microsoft::Web::WebView2::Win32::*};
use windows::core::{Interface, Result, BOOL, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, RECT};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Loading,
    Chat,
    Login,
    Blocked,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Status(Status),
    ReturnFocus,
    Close,
}

struct Session {
    id: u64,
    bounds: Cell<RECT>,
    controller: RefCell<Option<ICoreWebView2Controller>>,
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(controller) = self.controller.get_mut().take() {
            let _ = unsafe { controller.Close() };
        }
    }
}

pub struct Panel(Rc<Session>);

fn status(id: u64, next: Status) {
    win::push(Ev::Bit(id, Event::Status(next)));
}

fn destination() -> String {
    let mut input = String::new();
    if let Ok(file) = std::fs::File::open(crate::app::file("bit-url.txt")) {
        if file.take((links::LIMIT + 1) as u64).read_to_string(&mut input).is_err() {
            input.clear();
        }
    }
    links::start(&input).to_owned()
}

enum Target {
    Dot(String),
    #[cfg(test)]
    Fixture,
}

impl Panel {
    pub fn new(parent: isize, bounds: RECT) -> Self {
        Self::create(hwnd(parent), bounds, Target::Dot(destination()))
    }

    fn create(parent: HWND, bounds: RECT, target: Target) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let session = Rc::new(Session { id, bounds: Cell::new(bounds), controller: RefCell::new(None) });
        let weak = Rc::downgrade(&session);
        let folder = HSTRING::from(crate::app::file("BitWebView").as_os_str());
        let ready = wv::CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |result, env| {
            if weak.upgrade().is_none() {
                return Ok(());
            }
            let Some(env) = env.filter(|_| result.is_ok()) else {
                status(id, Status::Failed);
                return Ok(());
            };
            let created = wv::CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |result, controller| {
                let Some(controller) = controller.filter(|_| result.is_ok()) else {
                    status(id, Status::Failed);
                    return Ok(());
                };
                let Some(session) = weak.upgrade() else {
                    return unsafe { controller.Close() };
                };
                if configure(&controller, &session, target).is_err() {
                    let _ = unsafe { controller.Close() };
                    status(id, Status::Failed);
                } else {
                    session.controller.replace(Some(controller));
                }
                Ok(())
            }));
            if unsafe { env.CreateCoreWebView2Controller(parent, &created) }.is_err() {
                status(id, Status::Failed);
            }
            Ok(())
        }));
        status(id, Status::Loading);
        if unsafe { CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &folder, None, &ready) }.is_err() {
            status(id, Status::Failed);
        }
        Self(session)
    }

    pub fn id(&self) -> u64 {
        self.0.id
    }

    pub fn resize(&self, bounds: RECT) {
        if self.0.bounds.replace(bounds) != bounds {
            if let Some(c) = self.0.controller.borrow().as_ref() {
                let _ = unsafe { c.SetBounds(bounds) };
            }
        }
    }

    pub fn focus(&self) {
        if let Some(c) = self.0.controller.borrow().as_ref() {
            let _ = unsafe { c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC) };
        }
    }
}

fn configure(controller: &ICoreWebView2Controller, session: &Session, target: Target) -> Result<()> {
    let id = session.id;
    unsafe {
        controller.SetIsVisible(false)?;
        controller.SetBounds(session.bounds.get())?;
        controller.cast::<ICoreWebView2Controller4>()?.SetAllowExternalDrop(false)?;
        let web = controller.CoreWebView2()?;
        let settings = web.Settings()?;
        settings.SetAreHostObjectsAllowed(false)?;
        settings.SetIsWebMessageEnabled(false)?;
        settings.SetAreDevToolsEnabled(false)?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings.SetIsStatusBarEnabled(false)?;
        let forms = settings.cast::<ICoreWebView2Settings4>()?;
        forms.SetIsPasswordAutosaveEnabled(false)?;
        forms.SetIsGeneralAutofillEnabled(false)?;

        #[cfg(test)]
        let fixture = matches!(target, Target::Fixture);
        let mut token = 0;
        let blocked = Rc::new(Cell::new(false));
        let cancel = blocked.clone();
        web.add_NavigationStarting(
            &wv::NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut ptr = PWSTR::null();
                    args.SetCancel(true)?;
                    args.Uri(&mut ptr)?;
                    let uri = wv::take_pwstr(ptr);
                    let allowed = links::origin(&uri).is_some();
                    #[cfg(test)]
                    let allowed = allowed || (fixture && (uri == "about:blank" || uri.starts_with("data:text/html")));
                    cancel.set(!allowed);
                    if !allowed {
                        status(id, Status::Blocked);
                    } else {
                        args.SetCancel(false)?;
                        status(id, Status::Loading);
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_NavigationCompleted(
            &wv::NavigationCompletedEventHandler::create(Box::new(move |web, args| {
                if blocked.get() {
                    return Ok(());
                }
                if let (Some(web), Some(args)) = (web, args) {
                    let mut success = BOOL::default();
                    args.IsSuccess(&mut success)?;
                    #[cfg(test)]
                    if !fixture {
                        let mut code = 0;
                        args.cast::<ICoreWebView2NavigationCompletedEventArgs2>()?.HttpStatusCode(&mut code)?;
                        eprintln!("Public navigation HTTP status {code}");
                        success = BOOL::from(success.as_bool() && (200..300).contains(&code));
                    }
                    if !success.as_bool() {
                        status(id, Status::Failed);
                    } else {
                        let mut ptr = PWSTR::null();
                        web.Source(&mut ptr)?;
                        let uri = wv::take_pwstr(ptr);
                        let page = match links::origin(&uri) {
                            Some("chatgpt.com") => Status::Chat,
                            Some("auth.openai.com") => Status::Login,
                            #[cfg(test)]
                            None if fixture && (uri == "about:blank" || uri.starts_with("data:text/html")) => Status::Chat,
                            _ => Status::Blocked,
                        };
                        status(id, page);
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_NewWindowRequested(
            &wv::NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    args.SetHandled(true)?;
                    status(id, Status::Blocked);
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.cast::<ICoreWebView2_18>()?.add_LaunchingExternalUriScheme(
            &wv::LaunchingExternalUriSchemeEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    args.SetCancel(true)?;
                    status(id, Status::Blocked);
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
            &wv::DownloadStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    args.SetCancel(true)?;
                    status(id, Status::Blocked);
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_PermissionRequested(
            &wv::PermissionRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(args) = args {
                    // Deny first. Only the runtime can ask for an explicit microphone grant.
                    args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                    args.cast::<ICoreWebView2PermissionRequestedEventArgs3>()?.SetSavesInProfile(false)?;
                    let mut kind = COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION;
                    args.PermissionKind(&mut kind)?;
                    if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE {
                        let mut ptr = PWSTR::null();
                        let mut gesture = BOOL::default();
                        args.IsUserInitiated(&mut gesture)?;
                        args.Uri(&mut ptr)?;
                        if links::can_prompt_for_mic(&wv::take_pwstr(ptr), gesture.as_bool()) {
                            args.SetState(COREWEBVIEW2_PERMISSION_STATE_DEFAULT)?;
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_ProcessFailed(
            &wv::ProcessFailedEventHandler::create(Box::new(move |_, _| {
                status(id, Status::Failed);
                Ok(())
            })),
            &mut token,
        )?;
        controller.add_MoveFocusRequested(
            &wv::MoveFocusRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    args.SetHandled(true)?;
                    win::push(Ev::Bit(id, Event::ReturnFocus));
                }
                Ok(())
            })),
            &mut token,
        )?;
        controller.add_AcceleratorKeyPressed(
            &wv::AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut key = 0;
                    let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
                    args.VirtualKey(&mut key)?;
                    args.KeyEventKind(&mut kind)?;
                    if key == 0x1b && kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
                        args.SetHandled(true)?;
                        win::push(Ev::Bit(id, Event::Close));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        match target {
            Target::Dot(url) => web.Navigate(&HSTRING::from(url))?,
            #[cfg(test)]
            Target::Fixture => web.NavigateToString(windows::core::w!("<html><body>Offline Bit fixture</body></html>"))?,
        }
        controller.SetIsVisible(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::WindowsAndMessaging::*;

    fn wait_for(id: u64, expected: Status) {
        let until = Instant::now() + Duration::from_secs(25);
        while Instant::now() < until {
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            while let Some(event) = win::next() {
                if let Ev::Bit(received, Event::Status(current)) = event {
                    if received == id && current != Status::Loading {
                        assert_eq!(current, expected);
                        return;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("WebView2 did not complete the fixture");
    }

    #[test]
    #[ignore = "requires WebView2 and an empty temporary SMOOTH_HOME"]
    fn hidden_webview_loads_resizes_and_closes() -> Result<()> {
        use windows::core::w;
        let home = std::env::var_os("SMOOTH_HOME").expect("use an empty temporary SMOOTH_HOME");
        assert!(std::fs::read_dir(home).unwrap().next().is_none());
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let host = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!(""), WS_POPUP, 0, 0, 840, 812, None, None, None, None)?;
            let mut bounds = RECT { left: 18, top: 160, right: 622, bottom: 760 };
            let panel = Panel::create(host, bounds, Target::Fixture);
            wait_for(panel.id(), Status::Chat);
            bounds.right = 512;
            panel.resize(bounds);
            let mut actual = RECT::default();
            let c = panel.0.controller.borrow().clone().unwrap();
            c.Bounds(&mut actual)?;
            assert_eq!(bounds, actual);
            if std::env::var_os("BIT_TEST_PUBLIC_DOTS").is_some() {
                let fresh = Panel::create(host, RECT { left: 24, top: 176, right: 816, bottom: 756 }, Target::Dot(links::DOTS.into()));
                wait_for(fresh.id(), Status::Chat);
                drop(fresh);
            }
            // This reserved domain must be blocked before a network request.
            c.CoreWebView2()?.Navigate(w!("https://example.invalid/"))?;
            wait_for(panel.id(), Status::Blocked);
            let child = GetWindow(host, GW_CHILD)?;
            assert!(IsWindow(Some(child)).as_bool());
            let weak = Rc::downgrade(&panel.0);
            drop(c);
            drop(panel);
            assert!(weak.upgrade().is_none());
            assert!(!IsWindow(Some(child)).as_bool());
            DestroyWindow(host)?;
            CoUninitialize();
        }
        Ok(())
    }
}
