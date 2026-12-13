# Production Deployment Guide

## 1. Environment Variables
* `AETHERIAL_S3_BIND`: Network interface and port (default: `0.0.0.0:9000`).
* `AETHERIAL_S3_DATA_DIR`: Path to the mounted storage volume (default: `./s3_data`).
* `AETHERIAL_S3_ACCESS_KEY`: S3 Access Key ID for AWS Signature V4 authentication.
* `AETHERIAL_S3_SECRET_KEY`: S3 Secret Access Key for AWS Signature V4 authentication.

## 2. Filesystem & Volume Sizing
Format dedicated block volumes with **`XFS`** (recommended on Linux) to ensure dynamic inode allocation when storing millions of small objects alongside multi-gigabyte server snapshots or media assets.

## 3. Running 24/7 via `systemd` (Linux)
Generate the unit template with `aetherial-storage service install` or place the following in `/etc/systemd/system/aetherial-storage.service`:
```ini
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
Environment="AETHERIAL_S3_ACCESS_KEY=your_access_key"
Environment="AETHERIAL_S3_SECRET_KEY=your_secret_key"
ExecStart=/usr/local/bin/aetherial-storage server
Restart=always
RestartSec=2
LimitNOFILE=1048576

[Install]
WantedBy=multi-user.target
```
Enable and start the service:
```bash
sudo systemctl daemon-reload
sudo systemctl enable --now aetherial-storage
```

## 4. Sponsor & Design Partner Branding (`SPONSORS.json`)
To display official Sponsors or Design Partners on the CLI startup banner, place a `SPONSORS.json` file in the working directory:
```json
[
  { "name": "Acme Cloud Infrastructure", "url": "https://example.com" }
]
```
