# Bit inside Smooth Home

This experimental Windows fork embeds the official [ChatGPT Dots page](https://chatgpt.com/dots)
in the greeting pill using a WebView2 child window. Selecting Bit makes room
for the page by temporarily hiding media, timer and calendar. Switch tabs to
restore them. Use Settings > Home panel > Bit to hide the tab.

## Use the same dot

1. Select **Bit**, sign in manually with the same ChatGPT account and select
   the same workspace. Pick the existing dot and check the conversation history
   before sending anything. If the page offers to create a dot, check the account
   and workspace first. Smooth cannot select or verify a private chat for you.
2. Type in the message box. If ChatGPT offers microphone input, activate it
   there and decide whether to allow the browser permission request. Otherwise
   you can focus the box and press **Win + H** for Windows online voice typing.
   This uses Microsoft's speech service. Review the text before sending. No
   wake word, always-on listener or independent two-way voice engine is added.
3. **Focus chat** moves keyboard focus into the web view. **Reload** recreates
   it at the configured destination. Escape or the close button dismisses Home.
   Closing Home or changing tabs destroys the controller. Unsent work may be lost.

The web session is separate from an existing ChatGPT app or browser. It can
persist in `BitWebView` under the Smooth data directory. Sign out on shared PCs.
Keep this folder private. The host disables password autosave, host objects,
web messages, external drops, popups, downloads and external protocol launches.
Top-level navigation is restricted to HTTPS on `chatgpt.com` and
`auth.openai.com`. Other identity providers, popups or embedded sign-in checks
may prevent login. No login workaround or API key is used. The host denies
permission requests except a user-initiated microphone request from ChatGPT,
which is left to WebView2 to prompt for. Windows permissions still apply.

## Optional destination

Without a valid setting Bit opens the Dots page. To return to a particular
dot, save the URL copied from the official ChatGPT UI as one UTF-8 line without
BOM in `bit-url.txt` in the Smooth data folder (Settings > Privacy > Your data
> Open folder). Click **Reload**. Remove the file to reset. Never publish real
links or infer an ID from other identifiers.

- `https://chatgpt.com/dots?id=DOT_ID`
- `https://chatgpt.com/dots?id=DOT_ID&message_id=MESSAGE_ID`
- `https://chatgpt.com/c/CHAT_ID` explicitly selects a regular chat.

IDs accept ASCII letters, digits, hyphens and underscores. Dot and message IDs
also accept tilde and a single layer of percent encoding for allowed characters,
and need at least one letter or digit. Only the listed keys are allowed, once
each, in either order. No spaces or fragments. The file limit is 1024 bytes,
including any final LF or CRLF.

## Windows verification

Build with Rust 1.90 or later and a current WebView2 Runtime. The MSVC build
uses the static loader. For x64 GNU, place the Microsoft-signed x64
`WebView2Loader.dll` from the pinned webview2-com-sys crate beside the executable
and on the test process PATH. Keep the DLL with the executable.

```powershell
cargo fmt --all --check
cargo build --locked -p smooth-shell -j 1
$env:SMOOTH_HOME = (New-Item -ItemType Directory (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))).FullName
cargo test --workspace --locked -j 1 -- --test-threads=1
$env:SMOOTH_HOME = (New-Item -ItemType Directory (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))).FullName
cargo test -p smooth-shell --locked -j 1 hidden_webview_loads_resizes_and_closes -- --ignored --test-threads=1
.\target\debug\smooth.exe --render bit bit.png
.\target\debug\smooth.exe --render bit light.png light pl scale=1.5
```

The ignored WebView2 test creates a hidden host with an offline HTML fixture,
checks bounds, navigation blocking and teardown. Set `BIT_TEST_PUBLIC_DOTS=1`
for an additional request to the public Dots page in an empty profile. This
checks navigation only. Authenticated chat, voice and live keyboard behavior
need a manual test. The renderer only paints native controls and the loading
state. It never captures a conversation.

<img src="docs/images/bit-dark.png" width="320" alt="Bit loading in the dark Home panel"> <img src="docs/images/bit-light.png" width="320" alt="Bit loading with Polish labels and light theme">

For a live test use an isolated Windows session without another Smooth
running. Set `SMOOTH_HOME` to a new directory first and use `smooth.exe --try`.
A separate executable alone shares state by default. The fork disables
upstream update checks. Confirm the greeting pill opens, switch between
Bit and the other tabs, test keyboard navigation, dictation and denied mic
access, and confirm closing Home removes the page. Do not install the test build.
