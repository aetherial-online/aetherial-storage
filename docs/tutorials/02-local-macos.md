# Tutorial 02 — Local Setup on macOS (Apple Silicon & Intel)

This guide covers installing and running Ætherial Storage locally on macOS (`arm64` Apple Silicon and `x86_64` Intel) either natively or via Docker Desktop.

## Option A — Native Installation via Terminal

### 1. Install the Binary

Open **Terminal** and run:

```bash
curl -fsSL https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.sh | sh
```

*(If macOS Gatekeeper blocks a manually downloaded binary, clear the quarantine attribute with `xattr -d com.apple.quarantine /usr/local/bin/aetherial-storage`.)*

### 2. Start the S3 Server

Start the foreground server on `127.0.0.1:9000`:

```bash
AETHERIAL_S3_BIND=127.0.0.1:9000 AETHERIAL_S3_DATA_DIR=~/aetherial-data aetherial-storage server
```

### 3. Open the Interactive Console

In a second Terminal tab:

```bash
AETHERIAL_S3_DATA_DIR=~/aetherial-data aetherial-storage cli
```

Inside `aetherial-storage>`:

```text
mb mac-local-test
put ./README.md mac-local-test/README.md
ls mac-local-test
verify
exit
```

## Option B — Running via Docker Desktop on macOS

### 1. Start the Persistent Container

Docker automatically starts `aetherial-storage server` in the background on port `9000`:

```bash
docker run -d \
  --name aetherial-storage \
  --restart unless-stopped \
  -p 9000:9000 \
  -e AETHERIAL_S3_ACCESS_KEY=mac-dev-key \
  -e AETHERIAL_S3_SECRET_KEY=mac-dev-secret \
  -v "$HOME/aetherial-data:/data" \
  ghcr.io/aetherial-online/aetherial-storage:latest
```

### 2. Attach the Interactive CLI to the Running Container

```bash
docker exec -it aetherial-storage aetherial-storage cli
```
