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
Copy the link from ChatGPT in the browser. The supported shapes below use
placeholders. Never infer a Dot ID from another system or publish a real link.

- `https://chatgpt.com/c/CHAT_ID`
- `https://chatgpt.com/dots?id=DOT_ID`
- `https://chatgpt.com/dots?id=DOT_ID&message_id=MESSAGE_ID`

Chat IDs accept ASCII letters, digits, hyphens and underscores. Dot and
message IDs also allow tilde and one layer of percent encoding for those
characters. Each Dot or message ID needs at least one letter or digit.
Only the listed keys are allowed, once each, in either order. No fragments,
extra parameters, embedded URLs or spaces. Use a literal ampersand between
parameters. A final LF or CRLF is optional.

Keep the file outside Git. Smooth reads at most 1025 bytes per click and
falls back to the homepage for missing, unreadable, invalid or oversized
(over 1024 bytes) files. Remove the file to reset. The OS and browser receive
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

Before Dot support, on Windows with Rust 1.90 (GNU), the debug build and formatting check passed.
All 137 tests in smooth-core and smooth-shell passed, including configuration
migration, link validation and tab visibility. The local build lacked the
resource compiler for the executable icon. Live pill, screen reader and
browser interactions still need a separate Windows session.

For the Dot extension, four standalone Rust tests passed. An isolated file
test with a mock browser also passed. Rebuild before testing Dot links.
Opening a specific Dot still requires a real link copied from ChatGPT and
a browser session with access. No private destination ships with the fork.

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
