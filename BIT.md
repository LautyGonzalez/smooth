# Bit in Smooth Home

This fork adds a browser shortcut to the greeting pill's Home panel. It uses
Smooth's native segmented controls, focus handling and primary button. It does
not embed a chat, call an AI provider or require notification access.

## Local settings

Use Settings > Home panel > Bit to hide or restore it (`[home]` key `bit`, default
`true`). The initial tab remains Stash when enabled.

The default destination is https://chatgpt.com/. To target a conversation,
save one line of UTF-8 without BOM in `bit-url.txt` in Smooth's data directory
(`%LOCALAPPDATA%\Smooth`, or the directory specified by `SMOOTH_HOME`).
Use the exact prefix `https://chatgpt.com/c/` followed by an ID containing
only ASCII letters, digits, hyphens or underscores. No query or fragment.
Keep the file outside Git. Smooth reads at most 257 bytes on each click and
falls back to the homepage for missing, unreadable, invalid or oversized
(over 256 bytes) files. Remove the file to reset. The OS and browser receive
the URL and the browser can retain it in history. Sign in there if required.
If Windows blocks the browser, check the default HTTPS handler.

This branch disables automatic and manual upstream release checks. About
shows the Bit build label. Use a fresh SMOOTH_HOME to separate configuration,
stash, tasks, update state and taskbar markers. A separate executable alone
does not isolate that state. The render fixture selects Bit explicitly.

## Preview and verification

The built-in renderer uses fictional sample data. The left image is the dark
theme in English. The right tests longer Polish labels at 150% scale.

<img src="docs/images/bit-dark.png" width="320" alt="Bit selected beside Notifications, with an Open ChatGPT button"> <img src="docs/images/bit-light.png" width="320" alt="Light Home panel with Bit selected and Polish labels">

On Windows with Rust 1.90 (GNU), the debug build and formatting check passed.
All 137 tests in smooth-core and smooth-shell passed, including configuration
migration, link validation and tab visibility. The local build lacked the
resource compiler for the executable icon. Live pill, screen reader and
browser interactions still need a separate Windows session.

## Windows checks

Use a disposable Windows VM without Smooth running. Do not run another copy
beside a live installation, even with `--try`, because the single-instance
guard can contact the existing process. No installation is necessary.

```powershell
cargo test --workspace --locked -j 1
cargo build --locked -p smooth-shell -j 1
$env:SMOOTH_HOME = (New-Item -ItemType Directory (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))).FullName
.\target\debug\smooth.exe --render bit bit.png
.\target\debug\smooth.exe --render bit bit-light.png light pl scale=1.5
.\target\debug\smooth.exe --try
```

1. Click the greeting pill. Check Stash, To do and Notifications, including
   denied notification access. Switch to Bit and verify calendar placement.
2. Tab and Shift+Tab through the panel. Activate Bit and Open ChatGPT with
   Enter or Space. Verify the homepage opens once. Check Escape separately.
3. Repeat with a valid test conversation and then a malformed link. Verify
   fallback and confirm the URL isn't shown in the panel or config export.
4. Hide Bit, reopen Home and check the remaining tabs. Disable all tabs and
   verify that the list area collapses. Restore Bit as the only tab.
