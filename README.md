# Caps Layout

Caps Layout is a lightweight Windows utility written in Rust. Press Caps Lock to cycle through your configured keyboard layouts. Holding the key switches only once. The utility runs in the background without a console.

## Build and run

With Rust installed on Windows, build the release executable:

```powershell
cargo build --release
```

Run `target\release\caps-layout.exe`.

## Start at sign-in and restart on exit

1. Put `caps-layout.exe` and `Keep-CapsLayoutRunning.ps1` in the same folder.
2. Press Win+R, enter `shell:startup`, and create a shortcut in the folder that opens.
3. Use this shortcut target, replacing the example path with the full path to your copy of the script.

   ```text
   powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy RemoteSigned -File "C:\path\to\Keep-CapsLayoutRunning.ps1"
   ```

Open the shortcut to start monitoring in the current session. The script starts Caps Layout if needed and relaunches it about two seconds after it exits.
