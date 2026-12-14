# Tutorial 01 — Local Setup on Windows

This guide covers installing, running, and testing Ætherial Storage locally on Windows 10/11 or Windows Server using PowerShell.

## 1. Install the Prebuilt Binary

Open **PowerShell** and run the official one-line installer (automatically downloads the latest release, adds it to your user `PATH`, and unblocks the executable):

```bash
irm https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.ps1 | iex
```

*(Alternatively, build from source with `cargo build --release` and use `.\target\release\aetherial-storage.exe`.)*

Open a **new** PowerShell window to reload your `PATH`, then verify the binary:

```bash
aetherial-storage --help
```

## 2. Configure Local Storage Directory & Credentials

By default, data is stored in `.\s3_data` and the server listens on `0.0.0.0:9000`. To customize them for your current session:

```bash
$env:AETHERIAL_S3_BIND = "127.0.0.1:9000"
$env:AETHERIAL_S3_DATA_DIR = "C:\aetherial-data"
$env:AETHERIAL_S3_ACCESS_KEY = "local-dev-key"
$env:AETHERIAL_S3_SECRET_KEY = "local-dev-secret"
```

## 3. Start the S3 Server (Foreground vs. Background Daemon)

* **Option A — Foreground Mode (recommended during active development):**

  ```bash
  aetherial-storage server
  ```

  Press `Ctrl+C` at any time to flush active writes and shut down cleanly.

* **Option B — Background Daemon Mode:**

  ```bash
  aetherial-storage start
  aetherial-storage status
  aetherial-storage stop
  ```

## 4. Test via the Interactive CLI

Open a second PowerShell terminal and launch the interactive console:

```bash
aetherial-storage cli
```

Inside the `aetherial-storage>` prompt, run:

```text
mb win-local-test
put README.md win-local-test/README.md
ls win-local-test
verify
exit
```
