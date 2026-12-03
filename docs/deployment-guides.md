# Deployment & Block Storage Guides

## 1. Localhost & Docker Compose (Development & CI)

```bash
git clone https://github.com
cd aetherial-storage
docker compose up -d
```

Your S3 endpoint is now live at `http://localhost:9000`.

---

## 2. Dedicated Linux Server / Bare-Metal (`systemd` + HTTPS)

1. **Build the release binary:**

   ```bash
   cargo build --release
   sudo cp target/release/aetherial-storage /usr/local/bin/
   ```

2. **Create a dedicated system user and data directory:**

   ```bash
   sudo useradd --system --no-create-home --shell /bin/false aetherial
   sudo mkdir -p /var/lib/aetherial-storage
   sudo chown -R aetherial:aetherial /var/lib/aetherial-storage
   ```

3. **Create `/etc/systemd/system/aetherial-storage.service`:**

   ```ini
   [Unit]
   Description=Aetherial Storage (S3-Compatible Object Storage)
   After=network.target

   [Service]
   User=aetherial
   Group=aetherial
   Environment="AETHERIAL_S3_BIND=127.0.0.1:9000"
   Environment="AETHERIAL_S3_DATA_DIR=/var/lib/aetherial-storage"
   Environment="AETHERIAL_S3_ACCESS_KEY=REPLACE_WITH_STRONG_ACCESS_KEY"
   Environment="AETHERIAL_S3_SECRET_KEY=REPLACE_WITH_STRONG_SECRET_KEY"
   ExecStart=/usr/local/bin/aetherial-storage
   Restart=always
   RestartSec=3

   [Install]
   WantedBy=multi-user.target
   ```

4. **Enable & start with TLS termination via Caddy:**

   ```bash
   sudo systemctl daemon-reload
   sudo systemctl enable --now aetherial-storage
   ```

   Add to `/etc/caddy/Caddyfile`:

   ```caddyfile
   ://yourdomain.com {
       reverse_proxy 127.0.0.1:9000
   }
   ```

---

## 3. Mounting Cloud Block Storage (Scaleway, AWS EBS, Hetzner)

Attach an external NVMe/SSD Block Storage volume to keep data completely decoupled from your OS disk:

### Scaleway Block Storage (`b-ssd` / NVMe)

1. Attach a Block Storage volume in the Scaleway Console (appears as `/dev/sda` or `/dev/vdb`).
2. Format with `ext4` or `xfs` and mount persistently:

   ```bash
   sudo mkfs.ext4 -F /dev/vdb
   sudo mkdir -p /mnt/aetherial-data
   echo '/dev/vdb /mnt/aetherial-data ext4 defaults,nofail 0 2' | sudo tee -a /etc/fstab
   sudo mount -a
   sudo chown -R aetherial:aetherial /mnt/aetherial-data
   ```

3. Point `AETHERIAL_S3_DATA_DIR=/mnt/aetherial-data` in your systemd unit or Docker volume (`-v /mnt/aetherial-data:/data`).

### AWS EC2 + EBS NVMe Volume

1. Attach an `gp3` EBS volume (appears as `/dev/nvme1n1`).
2. Format and mount:

   ```bash
   sudo mkfs.xfs /dev/nvme1n1
   sudo mkdir -p /mnt/aetherial-data
   echo '/dev/nvme1n1 /mnt/aetherial-data xfs defaults,nofail 0 2' | sudo tee -a /etc/fstab
   sudo mount -a
   sudo chown -R aetherial:aetherial /mnt/aetherial-data
   ```

### Hetzner Cloud Volumes / Dedicated Storage Servers

1. Attach a Hetzner Volume (appears as `/dev/disk/by-id/scsi-0HC_Volume_<ID>`).
2. Mount at `/mnt/aetherial-data` and bind to `AETHERIAL_S3_DATA_DIR`.
