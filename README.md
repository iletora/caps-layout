# Caps Layout

Caps Layout is a lightweight Windows utility written in Rust. Press Caps Lock to cycle through your configured keyboard layouts. Holding the key switches only once. The utility runs in the background without a console.

## Build and run

With Rust installed on Windows, build the release executable:

```powershell
cargo build --release
```

Run `target\release\caps-layout.exe`. To start it when you sign in, place a shortcut to the executable in the Windows Startup folder (`shell:startup`).
