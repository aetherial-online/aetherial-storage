# Tutorial 07 — Complete Guide to the Internal CLI & OS Service Lifecycle

Every subcommand below can be invoked directly (`aetherial-storage <cmd>`) or interactively inside `aetherial-storage cli`.

## 1. Interactive Console & Help Commands

* `aetherial-storage cli` — Launches the interactive prompt (`aetherial-storage>`) with startup banner and live sponsor feed.
* `help` / `list` — Prints the full command reference inside the interactive shell.
* `sponsors` — Fetches and displays active Sponsors and Design Partners from `SPONSORS.json`.
* `update` — Downloads and installs the latest official release binary for your OS.
* `exit` / `quit` — Exits the interactive console cleanly.

## 2. Server & Background Daemon Commands

* `server` — Runs the S3-compatible HTTP server in the foreground (`Ctrl+C` triggers graceful shutdown).
* `start` — Starts `aetherial-storage server` as a detached background process and writes `aetherial-storage.pid` inside `AETHERIAL_S3_DATA_DIR`.
* `status` — Reports whether the background daemon is `RUNNING` (with PID) or `STOPPED`.
* `stop` — Terminates the background process recorded in `aetherial-storage.pid` and removes the PID file.

## 3. Installing & Removing the OS Service (`service install`)

### Linux (`systemd`)

1. Generate and install the service unit:

   ```bash
   sudo aetherial-storage service install | sudo tee /etc/systemd/system/aetherial-storage.service
   sudo systemctl daemon-reload
   sudo systemctl enable --now aetherial-storage
   ```

2. Check logs or remove the service completely:

   ```bash
   sudo journalctl -u aetherial-storage -f
   sudo systemctl disable --now aetherial-storage
   sudo rm -f /etc/systemd/system/aetherial-storage.service
   sudo systemctl daemon-reload
   ```

### Windows (Background Service / Scheduled Task)

1. Register an auto-start background service on Windows (run PowerShell as Administrator):

   ```powershell
   \$exe = (Get-Command aetherial-storage).Source
   schtasks /Create /TN "AetherialStorage" /TR "`"$exe`" server" /SC ONSTART /RU SYSTEM /F
   schtasks /Run /TN "AetherialStorage"
   ```

2. Stop and remove the Windows background task:

   ```powershell
   schtasks /End /TN "AetherialStorage"
   schtasks /Delete /TN "AetherialStorage" /F
   ```
