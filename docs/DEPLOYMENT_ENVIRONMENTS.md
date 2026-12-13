# Step-by-Step Deployment & Usage Guide (Local, Docker, Server & Cloud VPC)

This guide walks through exact, copy-pasteable setups for every environment.

---

## Scenario A — Local Workstation (macOS / Linux / Windows)

### 1. Install the Binary

* **macOS / Linux:**

```bash
curl -fsSL https://https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.sh | sh
```

* **Windows (PowerShell):**

```powershell
irm https://https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.ps1 | iex
```

### 2. Start the S3 Server & Interactive Console

* **Terminal 1 (Start S3 Endpoint on 127.0.0.1:9000):**

  ```bash
  aetherial-storage server
  ```

* **Terminal 2 (Open Interactive CLI):**

  ```bash
  aetherial-storage cli
  ```

  Inside `aetherial-storage>`:

  ```text
  mb my-local-bucket
  put ./README.md my-local-bucket/README.md
  ls my-local-bucket
  verify
  exit
  ```

---

## Scenario B — Docker (macOS Apple Silicon/Intel, Linux & Windows)

### 1. Start the Persistent Storage Container

The container starts `aetherial-storage server` automatically on port `9000` and persists all objects inside `./s3_data`:

```bash
docker run -d \
  --name aetherial-storage \
  --restart unless-stopped \
  -p 9000:9000 \
  -e AETHERIAL_S3_ACCESS_KEY=my-access-key \
  -e AETHERIAL_S3_SECRET_KEY=my-super-secret-key \
  -v "\$(pwd)/s3_data:/data" \
  ghcr.io/aetherial-online/aetherial-storage:latest
```

### 2. Use the Interactive CLI Inside the Running Container

You do **not** need to start a second server—attach directly to the running container:

```bash
docker exec -it aetherial-storage aetherial-storage cli
```

---

## Scenario C — Cloud VPC / Dedicated Bare-Metal Server (Ubuntu / Debian)

### 1. Prepare Dedicated Storage Volume (Recommended: XFS)

```bash
sudo mkfs.xfs -f /dev/sdb
sudo mkdir -p /var/lib/aetherial-storage
sudo mount /dev/sdb /var/lib/aetherial-storage
echo '/dev/sdb /var/lib/aetherial-storage xfs defaults,noatime 0 2' | sudo tee -a /etc/fstab
```

### 2. Install the Official Binary & Create Service User

```bash
curl -fsSL https://https://githubusercontent.com/install.sh | sh
sudo useradd --system --no-create-home --shell /usr/sbin/nologin aetherial
sudo chown -R aetherial:aetherial /var/lib/aetherial-storage
```

### 3. Configure `systemd` for 24/7 Production Operation

```bash
sudo tee /etc/systemd/system/aetherial-storage.service > /dev/null <<'EOF'
[Unit]
Description=Aetherial Object Storage
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=aetherial
Group=aetherial
Environment="AETHERIAL_S3_BIND=0.0.0.0:9000"
Environment="AETHERIAL_S3_DATA_DIR=/var/lib/aetherial-storage"
Environment="AETHERIAL_S3_ACCESS_KEY=CHANGE_ME_ACCESS_KEY"
Environment="AETHERIAL_S3_SECRET_KEY=CHANGE_ME_SECRET_KEY"
ExecStart=/usr/local/bin/aetherial-storage server
Restart=always
RestartSec=2
LimitNOFILE=1048576

[Install]
WantedBy=multi-user.target
EOF

sudo systemctl daemon-reload
sudo systemctl enable --now aetherial-storage
sudo systemctl status aetherial-storage
```

### 4. Expose Over HTTPS with Caddy (Automatic Let's Encrypt TLS)

```caddyfile
https://yourdomain.com {
    reverse_proxy 127.0.0.1:9000
}
```

### 5. Automated Off-Site Bucket Snapshots (`.asimg`)

Run a daily cron job to export an exact, SHA-256 verified `.asimg` clone of your production bucket:

```bash
AETHERIAL_S3_DATA_DIR=/var/lib/aetherial-storage aetherial-storage snapshot create prod-data /backups/prod-data-\$(date +%F).asimg
```

