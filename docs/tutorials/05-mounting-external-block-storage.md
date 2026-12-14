# Tutorial 05 — Mounting External Block Storage Volumes

In production, always store object data on an attached NVMe/SSD block volume decoupled from your operating system disk.

## 1. Scaleway Block Storage (`b-ssd` / NVMe)

1. Attach a Block Storage volume in the Scaleway Console (typically appears as `/dev/vdb` or `/dev/sda`).
2. Format with `XFS` (or `ext4`) and configure persistent mount in `/etc/fstab`:

   ```bash
   sudo mkfs.xfs -f /dev/vdb
   sudo mkdir -p /mnt/aetherial-data
   echo '/dev/vdb /mnt/aetherial-data xfs defaults,noatime,nofail 0 2' | sudo tee -a /etc/fstab
   sudo mount -a
   sudo chown -R aetherial:aetherial /mnt/aetherial-data
   ```

3. Set `AETHERIAL_S3_DATA_DIR=/mnt/aetherial-data` in your `systemd` unit or Docker volume (`-v /mnt/aetherial-data:/data`).

## 2. AWS EC2 + EBS NVMe Volume (`gp3` / `io2`)

1. Attach an EBS volume (typically appears as `/dev/nvme1n1`).
2. Format with `XFS` and mount persistently:

   ```bash
   sudo mkfs.xfs -f /dev/nvme1n1
   sudo mkdir -p /mnt/aetherial-data
   echo '/dev/nvme1n1 /mnt/aetherial-data xfs defaults,noatime,nofail 0 2' | sudo tee -a /etc/fstab
   sudo mount -a
   sudo chown -R aetherial:aetherial /mnt/aetherial-data
   ```

## 3. Hetzner Cloud Volumes / Dedicated Storage Servers

1. Attach a Hetzner Volume (appears under `/dev/disk/by-id/scsi-0HC_Volume_<ID>`).
2. Format and mount persistently:

   ```bash
   sudo mkfs.xfs -f /dev/disk/by-id/scsi-0HC_Volume_<ID>
   sudo mkdir -p /mnt/aetherial-data
   echo '/dev/disk/by-id/scsi-0HC_Volume_<ID> /mnt/aetherial-data xfs defaults,noatime,nofail 0 2' | sudo tee -a /etc/fstab
   sudo mount -a
   sudo chown -R aetherial:aetherial /mnt/aetherial-data
   ```