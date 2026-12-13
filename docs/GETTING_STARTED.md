# Getting Started with Ætherial Storage

**Ætherial Storage** is a standalone, zero-dependency, S3-compatible object storage server and CLI that runs anywhere—from a local laptop to bare-metal servers and containers.

## 1. Installation

### Option A — Build from Source
```bash
git clone https://github.com
cd aetherial-storage
cargo build --release
```

### Option B — Run via Docker
```bash
docker run -d --name aetherial-storage -p 9000:9000 -v ./s3_data:/data ghcr.io/aetherial-online/aetherial-storage:latest
```

## 2. Starting the Storage Server

Start the S3-compatible endpoint in the foreground (`127.0.0.1:9000` by default):
```bash
./target/release/aetherial-storage server
```
Press `Ctrl+C` at any time to flush active streams and shut down cleanly.

## 3. Interactive CLI & Complete End-to-End Walkthrough

Launch the interactive console (`cli`):
```bash
./target/release/aetherial-storage cli
```

Run the following complete walkthrough inside the `aetherial-storage>` prompt to verify bucket creation, atomic uploads, portable `.asimg` cloning, integrity checks, and version restore:

```text
mb demo-bucket
put README.md demo-bucket/docs/README.md
ls demo-bucket
snapshot create demo-bucket ./demo-backup.asimg
snapshot restore ./demo-backup.asimg demo-bucket-clone
ls demo-bucket-clone
verify
rm demo-bucket/docs/README.md
restore demo-bucket/docs/README.md
ls demo-bucket
exit
```
