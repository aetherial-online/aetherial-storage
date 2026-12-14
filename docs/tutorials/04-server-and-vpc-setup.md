# Tutorial 04 — Production Server, Cloud VPC & `systemd` Setup

This guide walks through deploying Ætherial Storage as an always-on 24/7 production service on a dedicated bare-metal server or Cloud VPC virtual machine (Ubuntu/Debian/RHEL).

## 1. Recommended Server Sizing & Network Posture

* **Compute:** 2–4 vCPU, 4–16 GB RAM (the binary itself uses `< 15 MB` RSS at idle; remaining host RAM acts as OS page cache for hot reads).
* **Storage Volume:** Dedicated NVMe/SSD volume formatted with **`XFS`** (recommended for dynamic inode allocation across millions of objects) or `ext4`.
* **VPC Security:** Place the storage node inside a private VPC subnet when possible, or restrict TCP port `9000` via firewall/security group to authorized application IPs or a local TLS reverse proxy.

## 2. Install Binary & Create Dedicated System User

```bash
curl -fsSL https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.sh | sh
sudo useradd --system --no-create-home --shell /usr/sbin/nologin aetherial
sudo mkdir -p /var/lib/aetherial-storage
sudo chown -R aetherial:aetherial /var/lib/aetherial-storage
```

## 3. Configure `systemd` Service (24/7 Auto-Restart)

Generate a template with `aetherial-storage service install` or write `/etc/systemd/system/aetherial-storage.service`:

```bash
sudo tee /etc/systemd/system/aetherial-storage.service > /dev/null <<'EOF'
[Unit]
Description=Aetherial Storage (S3-Compatible Object Storage)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=aetherial
Group=aetherial
Environment="AETHERIAL_S3_BIND=127.0.0.1:9000"
Environment="AETHERIAL_S3_DATA_DIR=/var/lib/aetherial-storage"
Environment="AETHERIAL_S3_ACCESS_KEY=REPLACE_WITH_STRONG_ACCESS_KEY"
Environment="AETHERIAL_S3_SECRET_KEY=REPLACE_WITH_STRONG_SECRET_KEY"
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

## 4. Automatic HTTPS Termination with Caddy

Add your domain to `/etc/caddy/Caddyfile` for automatic Let's Encrypt TLS 1.3 certificates:

```caddyfile
https://yourdomain.com {
    reverse_proxy 127.0.0.1:9000
}
```

Reload Caddy:

```bash
sudo systemctl reload caddy
```
