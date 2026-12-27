# Bit in Smooth Home

This is a **local chat UI preview** for Windows, based on Smooth v0.5.0.
Click the greeting pill, then select **Bit**. The native composer replaces
the timer and calendar while this tab is open. Switch tabs to get them back.
Use Settings > Home panel > Bit to hide the preview.

<img src="docs/images/bit-empty.png" width="280" alt="Empty local Bit preview with a text field"> <img src="docs/images/bit-dark.png" width="280" alt="Bit in dark mode with a labeled example and two local messages"> <img src="docs/images/bit-light.png" width="280" alt="Light mode in Polish at 150 percent scaling">

## Try the controls

- Type in **Message Bit** and press Enter or click the up arrow. Empty
  messages have no action. The input stays ready for the next message.
- The bubble labeled **Bit · Example** is fixed example text. There is no
  model behind it. No message is sent, queued, logged or read from ChatGPT.
- Scroll to review earlier bubbles. To reuse a message, select it with an
  empty draft. An existing draft is preserved.
- Tab and Shift+Tab navigate controls. Escape closes Home. The trash
  button clears the preview and its draft. Switching tabs retains both.
- The last 32 messages live in memory until cleared or Smooth exits. The
  single-line editor has Smooth’s standard limit of 2,000 characters. As
  with other native text fields, assistive technology can access the text.
  Use made-up data when testing.

Bit uses no account, conversation URL, embedded browser, microphone,
clipboard automation, API key, extra service or notification permission.
This branch ignores files from the earlier browser prototype. It does
not change what other Smooth features can access. The fork disables the
upstream updater. The original GPL license and attribution apply.

## Build and check on Windows

Use a new empty state directory. The executable alone does not isolate
settings, tasks, stash, update state or taskbar markers.

```powershell
$env:SMOOTH_HOME = (New-Item -ItemType Directory (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))).FullName
cargo fmt --all --check
cargo test --workspace --locked -j 1 -- --test-threads=1
cargo test --locked -p smooth-shell -j 1 bit_home_offscreen_controls -- --ignored --test-threads=1
cargo build --locked -p smooth-shell -j 1
.\target\debug\smooth.exe --render bit-empty empty.png
.\target\debug\smooth.exe --render bit dark.png
.\target\debug\smooth.exe --render bit light.png light pl scale=1.5
.\target\debug\smooth.exe --render bit-long long.png
.\target\debug\smooth.exe --render home home.png
```

The render commands use fictional data and never start the desktop shell.
The graphics test checks the actual Home controls at two sizes and scales.
For an interactive trial, use a separate Windows session without another
Smooth running. The single-instance guard can contact a running copy even
when the state directories differ.

```powershell
if (Get-Process -Name smooth -ErrorAction SilentlyContinue) { throw 'A copy of Smooth is already running' }
.\target\debug\smooth.exe --try
```

Check the greeting pill, keyboard, screen reader, focus after submitting,
long messages, clearing, and returning to the other tabs with notification
access denied. Use Settings > About > Quit to exit. No installation required.
