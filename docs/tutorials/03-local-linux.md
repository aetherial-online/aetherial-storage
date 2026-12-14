# Tutorial 03 — Local Setup on Linux (Desktop & Workstation)

This guide covers installing and running Ætherial Storage locally on Linux (`x86_64` and `ARM64`) either natively or via Docker Compose.

## Option A — Native One-Line Install

### 1. Install to `/usr/local/bin`

```bash
curl -fsSL https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.sh | sh
```

### 2. Start the S3 Server & Interactive Console

* **Terminal 1 (Foreground S3 Endpoint):**

  ```bash
  AETHERIAL_S3_BIND=127.0.0.1:9000 AETHERIAL_S3_DATA_DIR=~/aetherial-data aetherial-storage server
  ```

* **Terminal 2 (Interactive CLI):**

  ```bash
  AETHERIAL_S3_DATA_DIR=~/aetherial-data aetherial-storage cli
  ```

### 3. Background Daemon Management

```bash
aetherial-storage start
aetherial-storage status
aetherial-storage stop
```

## Option B — Local Development with Docker Compose

Clone the repository and launch the pre-configured `docker-compose.yml` stack:

```bash
git clone https://github.com/aetherial-online/aetherial-storage.git
cd aetherial-storage
docker compose up -d
```

Your S3 endpoint is live at `http://localhost:9000`. Attach the interactive console anytime with:

```bash
docker exec -it aetherial-storage aetherial-storage cli
```