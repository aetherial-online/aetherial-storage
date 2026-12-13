# Ætherial Storage — Architectural Specification, Deployment & Release Blueprint

**Ætherial Storage** (`aetherial-storage`) is a lightweight, zero-dependency, **S3-compatible object storage server** written in pure Rust.

Engineered as a modern, ultra-lean drop-in replacement for legacy JVM/Go storage servers and deprecated MinIO Docker images, `aetherial-storage` runs as a single static binary with **sub-15 MB idle RAM usage**, **AWS Signature V4 authentication**, and **crash-safe atomic commits** directly over local or cloud block volumes.

---

## 1. Core Architecture & Storage Engine

### 1.1 Database-Free Filesystem Layout

Unlike distributed object stores that require heavy external metadata databases (etcd, Cassandra, PostgreSQL), `aetherial-storage` maps S3 buckets and object keys directly onto POSIX/NTFS directory trees and NVMe/SSD block devices:

```text
+-----------------------------------------------------------------------+
|                         S3-COMPATIBLE CLIENTS                         |
|   [aws-cli]   [boto3]   [aws-sdk-rust]   [@aws-sdk/client-s3]  [rclone]|
+-----------------------------------+-----------------------------------+
                                    |  HTTP/1.1 & HTTP/2 (AWS SigV4)
                                    v
+-----------------------------------------------------------------------+
|                AETHERIAL-STORAGE BINARY (< 15 MB IDLE RAM)            |
|  +-----------------------------------------------------------------+  |
|  | AWS Signature V4 Authenticator (HMAC-SHA256 Payload & Header)   |  |
|  +-----------------------------------------------------------------+  |
|  | Path Traversal Guard & Bucket/Key Sanitizer                     |  |
|  +-----------------------------------------------------------------+  |
|  | Crash-Safe Atomic Commit Engine:                                |  |
|  |   Write to `.tmp.<uuid>` -> `fsync()` -> Atomic POSIX/NTFS Rename|  |
|  +-----------------------------------------------------------------+  |
+-----------------------------------+-----------------------------------+
                                    |  Direct Filesystem Syscalls
                                    v
+-----------------------------------------------------------------------+
|                    LOCAL OR CLOUD NVMe / SSD VOLUME                   |
|  s3_data/                                                             |
|   ├── aetherial-cp-root/                                              |
|   │    └── 0195a8f2-7c10-7000-8000-000000000001.aetherial             |
|   └── customer-bucket-01/                                             |
|        └── 0195a8f4-11b0-7000-8000-000000000042.aetherial             |
+-----------------------------------------------------------------------+
```

### 1.2 Why `aetherial-storage` Is Ideal for Zero-Knowledge & Opaque Workloads

* **Zero Metadata Leakage:** Object keys are stored verbatim as atomic files—perfect for storing opaque `.aetherial` encrypted shards or `.hercules` analytical segments without leaking internal schema details.
* **Sub-Millisecond Startup & Minimal Footprint:** Starts in `< 5 ms` and leaves 99%+ of host RAM available to the Linux kernel page cache for hot object reads.
* **Crash-Safe Atomic Commits:** Every `PUT` writes to a hidden staging file, flushes to disk, and performs an atomic rename—eliminating partial writes or torn reads during power loss.

---

## 2. Deployment Blueprints (Local Dev, Scaleway & AWS Zero-Trust)

### 2.1 Local Development (Single Binary or Docker)

```bash
# Direct binary execution
AETHERIAL_S3_BIND="127.0.0.1:9000" \
AETHERIAL_S3_DATA_DIR="./s3_data" \
AETHERIAL_S3_ACCESS_KEY="aetherialadmin" \
AETHERIAL_S3_SECRET_KEY="aetherialsecret" \
./aetherial-storage
```

### 2.2 Production Cloud Blueprints (Air-Gapped Storage Tier)

In production, `aetherial-storage` is deployed in an **Air-Gapped Private Subnet** with **zero public IP** and firewall rules permitting TCP port `9000` (behind TLS 1.3) **exclusively from authorized compute/Control-Plane private IPs**:

| Parameter | **Scaleway Production Blueprint** | **AWS Production Blueprint** |
| :--- | :--- | :--- |
| **Compute Instance** | `PRO2-XS` / `GP1-XS` (4 vCPU, 16 GB RAM for OS Page Cache) | `r7g.large` ARM64 Graviton (2 vCPU, 16 GB RAM for OS Page Cache) |
| **Block Volume** | Scaleway Block Storage NVMe (15k IOPS, formatted `XFS`) | AWS EBS `gp3` (16,000 IOPS, 1,000 MB/s throughput, formatted `XFS`) |
| **Max Capacity** | Up to 10 TB per volume (scalable via LVM/RAID) | Up to 16 TB per `gp3` volume (64 TB on `io2`) |
| **Network Isolation** | Private VPC only; firewall whitelisted to CP/Runtime IP | Air-gapped Private Subnet; Security Group restricted to Tier-2 SG |
| **Durability / Backups** | Scheduled incremental Block Storage snapshots every 6h | Automated EBS incremental snapshots + cross-AZ replication |

*(Note: Formatting the attached volume with **`XFS`** instead of `ext4` provides dynamic inode allocation, supporting billions of small `.aetherial` or `.hercules` objects without inode exhaustion.)*

---

## 3. Releases, Packaging & Lifecycle Management

### 3.1 Prebuilt Native Binaries (GitHub Releases)

Every release publishes zero-dependency static executables with SHA-256 checksums:

* **Linux:** `aetherial-storage-linux-x86_64-musl` (static) and `aetherial-storage-linux-aarch64-musl` (ARM64 / AWS Graviton), plus `.deb` and `.rpm` packages.
* **Windows:** `aetherial-storage-windows-x86_64.exe` + `.msi` installer.
* **macOS:** `aetherial-storage-macos-aarch64` (Apple Silicon) and `aetherial-storage-macos-x86_64`, plus Homebrew tap (`brew install aetherial-online/tap/aetherial-storage`).
* **Crates.io:** `cargo install aetherial-storage`.

### 3.2 Minimalist Multi-Arch Docker Image (`< 10 MB`)

```bash
docker run -d --name aetherial-storage --restart unless-stopped \
  -p 9000:9000 \
  -v /mnt/nvme/s3_data:/data \
  -e AETHERIAL_S3_DATA_DIR=/data \
  -e AETHERIAL_S3_ACCESS_KEY=aetherialadmin \
  -e AETHERIAL_S3_SECRET_KEY=aetherialsecret \
  ghcr.io/aetherial-online/aetherial-storage:latest
```

### 3.3 Production Service Setup (`systemd` on Linux)

Create `/etc/systemd/system/aetherial-storage.service` so the storage node starts automatically at boot and stays up 24/7:

```ini
[Unit]
Description=Aetherial S3-Compatible Object Storage
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=aetherial
Group=aetherial
Environment="AETHERIAL_S3_BIND=10.0.2.10:9000"
Environment="AETHERIAL_S3_DATA_DIR=/mnt/nvme/s3_data"
Environment="AETHERIAL_S3_ACCESS_KEY=your_access_key"
Environment="AETHERIAL_S3_SECRET_KEY=your_secret_key"
ExecStart=/usr/local/bin/aetherial-storage
Restart=always
RestartSec=2
LimitNOFILE=1048576

[Install]
WantedBy=multi-user.target
```

---

## 4. Standard S3 Client Compatibility

Because `aetherial-storage` implements standard **AWS Signature V4 (HMAC-SHA256)** over HTTP, no custom SDK is required—any existing S3 tool works out of the box:

* **AWS CLI:**

  ```bash
  aws --endpoint-url http://127.0.0.1:9000 s3 mb s3://aetherial-cp-root
  aws --endpoint-url http://127.0.0.1:9000 s3 cp ./shard.aetherial s3://aetherial-cp-root/
  ```

* **Python (`boto3`):**

  ```python
  import boto3

  s3 = boto3.client(
      "s3",
      endpoint_url="http://127.0.0.1:9000",
      aws_access_key_id="aetherialadmin",
      aws_secret_access_key="aetherialsecret",
  )
  s3.create_bucket(Bucket="aetherial-cp-root")
  s3.put_object(Bucket="aetherial-cp-root", Key="test.aetherial", Body=b"AEB\x01...")
  ```

---

## 5. Verification Tests & Benchmark Suite

1. **T1 — AWS SigV4 Compatibility:** Validates `CreateBucket`, `PutObject`, `GetObject`, `DeleteObject`, `HeadObject`, and `ListObjectsV2` against `aws-cli`, `boto3`, and `object_store`.
2. **T2 — Path Traversal & Security Hardening:** Rejects `../` traversal payloads, invalid SigV4 signatures, and clock-skew replay attempts (`> 15 min`).
3. **T3 — Crash-Safe Atomic Commits:** Kills the process mid-`PutObject` across 10,000 concurrent uploads; verifies zero partial/corrupted files exist in `AETHERIAL_S3_DATA_DIR`.
4. **T4 — Resource & Throughput Benchmarks:**
   * **Idle Memory Footprint:** `< 15 MB` RSS.
   * **Cold Boot Time:** `< 5 ms`.
   * **Small-Object (`4 KB` – `64 KB` shard) Concurrent Throughput:** Saturates NVMe IOPS and 10 Gbps private VPC links with near-zero CPU overhead.
