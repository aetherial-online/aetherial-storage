# Ætherial Storage (`aetherial-storage`)

**Lightweight, Zero-Dependency, S3-Compatible Universal Object Storage & Interactive CLI written in Rust.**

[![CI](https://github.com/aetherial-online/aetherial-storage/actions/workflows/ci.yml/badge.svg)](https://github.com/aetherial-online/aetherial-storage/actions/workflows/ci.yml)
[![Release v1.0.0 Matrix](https://github.com/aetherial-online/aetherial-storage/actions/workflows/release.yml/badge.svg)](https://github.com/aetherial-online/aetherial-storage/actions/workflows/release.yml)

---

## Navigation

### Table of Contents (In This README)

* [About Ætherial Storage](#about-ætherial-storage)
* [Features & Architectural Comparison](#features--architectural-comparison)
* [Quick Start](#quick-start)
* [CLI Reference](#cli-reference)
* [Tutorials](#tutorials)
* [Architecture & Specification](#architecture--specification)
  * [1. Core Design Philosophy](#1-core-design-philosophy)
  * [2. System Architecture](#2-system-architecture)
  * [3. Universal Workload Capabilities](#3-universal-workload-capabilities)
  * [4. Native Built-In CLI](#4-native-built-in-cli)
  * [5. S3 API Compatibility Matrix & Configuration](#5-s3-api-compatibility-matrix--configuration)
  * [6. Supported Platforms & Container Deployment](#6-supported-platforms--container-deployment)
* [Sponsors & Design Partners](#official-sponsors--design-partners)
* [License & Dual-Licensing](#dual-licensing-gnu-agplv3--commercial-license)

---

## About Ætherial Storage

**Ætherial Storage** (`aetherial-storage`) is a standalone, zero-dependency, **S3-compatible object storage engine** engineered to run on any operating system, bare-metal server, virtual machine, edge node, or cloud provider.

Designed as an independent, universal storage product, it requires **no external metadata databases**, consumes **less than 15 MB of RAM at idle**, ships with its own **integrated CLI**, and handles **any type of binary payload**—from multi-gigabyte server disk snapshots and AI model weights to media assets, backups, documents, and encrypted shards.

---

## Features & Architectural Comparison

**Ætherial Storage** is built for engineers, DevOps teams, and AI pipelines that need a **fast, deterministic, S3-compatible object store** without the operational weight of distributed clusters or JVM/Go runtimes.

### What Makes It Stand Out

* **Single Static Binary (< 10 MB RAM idle)**: Zero external databases, zero metadata daemons, zero config sprawl. Starts in **< 5 milliseconds**.
* **Crash-Safe Atomic Writes**: Every `PutObject` writes to a temporary file, flushes via `fsync`, and atomically renames into place—guaranteeing zero partial or corrupted objects on power loss.
* **Built-In Versioning & Instant Restore**: Overwriting or deleting an object automatically archives its previous state (`_versions/`). Recover any file in one command (`restore <bucket>/<key>`) without configuring complex lifecycle rules.
* **Portable Bucket Imaging (`.asimg`)**: Package an entire bucket—including keys, byte sizes, original modification timestamps, and SHA-256 checksums—into a single `.asimg` file (`snapshot create`) and clone it bit-for-bit to any server (`snapshot restore`).
* **Unified Server + Interactive CLI (`cli`)**: Manage buckets, run integrity audits (`verify`), benchmark disk throughput (`bench`), and control background daemons from a single executable.

### Quick Comparison

| Capability | Ætherial Storage | Traditional S3 Servers (e.g., MinIO) |
| :--- | :--- | :--- |
| **Deployment Footprint** | 1 static Rust binary (~8 MB) | Heavy runtime + multi-process overhead |
| **Cold Start Time** | **< 5 ms** | Seconds |
| **Portable Bucket Cloning** | Native `.asimg` single-file image | Requires external sync tools (`mc mirror`) |
| **Zero-Config Object Restore** | Built-in (`restore <bucket>/<key>`) | Requires explicit bucket versioning setup |
| **Interactive Console & Bench** | Built into the main binary (`cli`) | Separate client binary required |

---

## Quick Start

### Linux / macOS

```bash
curl -fsSL https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.sh | sh
```

### Windows (PowerShell)

```bash
irm https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.ps1 | iex
```

### Docker (Official GHCR Image)

```bash
docker run -d --name aetherial-storage -p 9000:9000 -v ./s3_data:/data ghcr.io/aetherial-online/aetherial-storage:latest
```

### Running Server vs. Interactive CLI

* **Native installs (`curl` / `irm`):** Download the binary only. Run `aetherial-storage server` to expose the S3 HTTP API on port `9000`, and `aetherial-storage cli` to manage buckets, snapshots, and diagnostics interactively.
* **Docker (`docker run`):** Automatically starts the S3 server in the background. Attach to the interactive console anytime with `docker exec -it aetherial-storage aetherial-storage cli`.

### OpenAPI Specification (`S3-Compatible HTTP API`)

Download or inspect the full OpenAPI 3.1 schema: **[`docs/openapi.yaml`](docs/openapi.yaml)**

To preview the interactive Swagger UI documentation locally in your browser:

```bash
# Linux / macOS
docker run --rm -p 8080:8080 -e SWAGGER_JSON=/docs/openapi.yaml -v "$(pwd)/docs:/docs" swaggerapi/swagger-ui

# Windows (PowerShell)
docker run --rm -p 8080:8080 -e SWAGGER_JSON=/docs/openapi.yaml -v "${PWD}/docs:/docs" swaggerapi/swagger-ui
```

Once running, open **`http://localhost:8080`** in your browser to explore and test every endpoint interactively.

---

## CLI Reference

Every command can be executed either directly from your system shell (`aetherial-storage <command>`) or inside the interactive REPL console (`aetherial-storage cli`).

## 1. Console & Help Commands

* `cli`: Opens the interactive terminal console with banner, sponsor credits, and command prompt.
* `help` / `list`: Displays the full list of supported commands and usage syntax.
* `sponsors`: Prints active Sponsors and Design Partners loaded from `SPONSORS.json`.
* `exit` / `quit`: Exits the interactive console cleanly.

## 2. Server & Process Lifecycle

* `server`: Starts the S3-compatible HTTP server in the foreground.
* `start`: Spawns the storage server as a detached background daemon and writes `aetherial-storage.pid`.
* `status`: Checks whether the background daemon is running and prints the active data directory.
* `stop`: Sends a termination signal to the background daemon and cleans up its PID file.
* `service install`: Outputs a ready-to-use `systemd` service unit configuration for always-on Linux deployments.

## 3. Bucket & Object Operations

* `mb <bucket>`: Creates a new storage bucket (lowercase alphanumeric, `-`, and `.`, up to 63 chars).
* `rb <bucket>`: Deletes an empty bucket (automatically cleans up internal multipart/versioning metadata).
* `ls [bucket]`: Lists all buckets when called without arguments, or lists all objects with byte size and ISO timestamp inside `<bucket>`.
* `put <src_file> <bucket>/<key>`: Uploads any local file atomically (`.tmp` -> `fsync` -> atomic rename) and archives any previous version.
* `get <bucket>/<key> <dst_file>`: Downloads an object from `<bucket>/<key>` to a local file path.
* `rm <bucket>/<key>`: Removes an object while archiving its previous state inside `_versions/`.
* `restore <bucket>/<key>`: Restores the most recently overwritten or deleted version of an object.

## 4. Snapshots, Diagnostics & Benchmarks

* `snapshot create <bucket> <out.asimg>`: Exports an entire bucket into a portable `.asimg` image preserving keys, byte sizes, timestamps, and SHA-256 hashes.
* `snapshot restore <in.asimg> <target_bucket>`: Clones a `.asimg` image into `<target_bucket>`, verifying every SHA-256 hash and restoring original file modification times.
* `verify` / `stats`: Scans every bucket and object on disk, verifies SHA-256 integrity, and prints total object and byte counts.
* `bench`: Executes a built-in write throughput benchmark (`500 x 64 KB` atomic object writes) and reports elapsed milliseconds and `MB/s`.

---

## Tutorials

### Local Environment Setup

* [01. Local Setup on Windows (PowerShell & Background Daemon)](docs/tutorials/01-local-windows.md)
* [02. Local Setup on macOS (Apple Silicon, Intel & Docker Desktop)](docs/tutorials/02-local-macos.md)
* [03. Local Setup on Linux (Desktop, Workstation & Docker Compose)](docs/tutorials/03-local-linux.md)

### Production Infrastructure & Block Storage

* [04. Production Server, Cloud VPC, `systemd` & Caddy HTTPS Setup](docs/tutorials/04-server-and-vpc-setup.md)
* [05. Mounting External Block Storage (`XFS`/`ext4`, Scaleway, AWS EBS, Hetzner)](docs/tutorials/05-mounting-external-block-storage.md)

### Storage Operations, CLI, Snapshots & SDKs

* [06. Creating, Updating & Managing Buckets and Objects](docs/tutorials/06-buckets-and-objects.md)
* [07. Complete Guide to the Internal CLI & OS Service Lifecycle](docs/tutorials/07-internal-cli-and-service-commands.md)
* [08. Bucket Snapshots (`.asimg`), Cross-Instance Restore & `cron`](docs/tutorials/08-snapshots-and-cross-instance-restore.md)
* [09. Hash Verification (`SHA-256`), Versioning Restore & Benchmarks](docs/tutorials/09-integrity-versioning-and-benchmarks.md)
* [10. Environment Variables (`AETHERIAL_S3_*`) & Custom Branding](docs/tutorials/10-environment-variables-and-branding.md)
* [11. Connecting External S3 SDKs & Tools (`boto3`, `aws-cli`, `rclone`)](docs/tutorials/11-s3-sdks-and-client-tools.md)

---

## Architecture & Specification

### 1. Core Design Philosophy

* **100% Provider-Agnostic:** Runs identically on any Linux, Windows, or macOS machine—whether on a local workstation, an air-gapped bare-metal server, a private VPC, or any cloud provider.
* **Zero External Dependencies:** A single self-contained static executable. No JVM, no Go runtime, no external consensus cluster, and no metadata database (`etcd`, `PostgreSQL`, or `Cassandra`) to maintain.
* **Payload-Agnostic Universal Storage:** Treats every object as an immutable, arbitrary byte stream. Stores server disk images (`.img`, `.qcow2`, `.raw`), compressed archives (`.tar.zst`, `.zip`), AI/ML checkpoints (`.safetensors`, `.onnx`), media files (`4K` video, audio, 3D assets), documents (`.pdf`, `.parquet`), and opaque containers (`.aetherial`, `.hercules`) with identical reliability.
* **Full Self-Management via Built-In CLI:** Manages service lifecycle, buckets, objects, integrity audits, and full bucket cloning directly from the native `aetherial-storage` binary without requiring third-party CLI tools.

### 2. System Architecture

### 2.1 High-Level Data Flow & Process Architecture

```text
+-----------------------------------------------------------------------+
|                     CLIENTS & MANAGEMENT INTERFACES                   |
|  [aetherial-storage CLI]   [S3 SDKs / HTTP Clients]   [Backup Tools]  |
+------------+------------------------+-----------------------+---------+
             |                        |                       |
             | (Local IPC / HTTP)     | (S3 API + SigV4)      | (Multipart)
             v                        v                       v
+-----------------------------------------------------------------------+
|              AETHERIAL-STORAGE SERVER (< 15 MB IDLE RAM)              |
|  +-----------------------------------------------------------------+  |
|  | Authentication & Security Layer:                                |  |
|  |   - AWS Signature V4 (HMAC-SHA256 Header & Payload Signing)     |  |
|  |   - Strict Path Traversal & Bucket Name Sanitization            |  |
|  |   - Clock-Skew Replay Protection                                |  |
|  +-----------------------------------------------------------------+  |
|  | Object & Streaming Engine:                                      |  |
|  |   - Single-Pass Streaming PUT / GET / HEAD / DELETE / LIST      |  |
|  |   - Byte-Range Streaming (HTTP 206 Partial Content)             |  |
|  |   - Parallel Multipart Upload & Server-Side Part Assembly       |  |
|  +-----------------------------------------------------------------+  |
|  | Crash-Safe Atomic Commit & Integrity Engine:                    |  |
|  |   - Stage to `.tmp.<uuid>` -> `fsync()` -> Atomic OS Rename     |  |
|  |   - Per-Object Checksum Verification & Bucket Snapshot Imaging  |  |
|  +-----------------------------------------------------------------+  |
+-----------------------------------+-----------------------------------+
                                    | (Direct Filesystem Syscalls)
                                    v
+-----------------------------------------------------------------------+
|                   ANY BLOCK / LOCAL FILESYSTEM VOLUME                 |
|  <data_dir>/                                                          |
|   ├── server-backups/                                                 |
|   │    ├── prod-node-01-snapshot.qcow2                                |
|   │    └── db-dump-2026-12-13.tar.zst                                 |
|   ├── ai-models/                                                      |
|   │    └── llama-weights-fp16.safetensors                             |
|   └── app-assets/                                                     |
|        └── media/2026/launch-4k.mp4                                   |
+-----------------------------------------------------------------------+
```

### 2.2 Crash-Safe Atomic Commit Protocol

Every write operation (`PUT` or `CompleteMultipartUpload`) guarantees zero partial writes or corrupted files even under sudden power loss or `SIGKILL`:

1. Incoming bytes stream directly into a hidden staging file (`.tmp.<uuid7>`) inside the target volume.
2. Once the byte stream completes and checksums match, the engine issues a hardware `fsync()`.
3. The staging file is atomically renamed to its final object key path via OS-level atomic rename (`rename` on POSIX / `MoveFileEx` on NTFS).
4. Concurrent readers either see the previous complete version of the object or the newly committed complete version—never a half-written file.

### 2.3 Advanced Architecture Diagram

Complete Architecture Diagram showing Request Lifecycle, Streaming, Atomic Commit & .asimg Engine

```text
====================================================================================================
                               AETHERIAL-STORAGE v1.0.0 ARCHITECTURE
====================================================================================================

  [ S3 SDKs / HTTP Clients ]                     [ Unified Binary CLI (`aetherial-storage`) ]
  (boto3, aws-cli, rclone,                       (cli REPL, mb/put/get/rm/restore, verify,
   aws-sdk-rust, curl)                            snapshot create/restore, bench, service)
              |                                                       |
              |  HTTP/1.1 & HTTP/2 (Port 9000)                        |  Direct Engine / FS Calls
              v                                                       v
+--------------------------------------------------------------------------------------------------+
|  AXUM ASYNC HTTP ROUTER  (`src/main.rs` & `src/handlers.rs`)                                     |
|  * Graceful Shutdown (`SIGINT`/`SIGTERM` stream drain)                                           |
|  * Query & Header Extraction (`?prefix=`, `?uploads`, `?uploadId=`, `?partNumber=`, `Range:`)    |
+------------------------------------------------+-------------------------------------------------+
                                                 |
                                                 v
+--------------------------------------------------------------------------------------------------+
|  SECURITY & AUTHENTICATION GATEWAY (`src/auth_sigv4.rs` & `src/storage_fs.rs`)                   |
|  1. AWS Signature V4 (`AWS4-HMAC-SHA256`) constant-time (`subtle`) signature verification        |
|  2. Anti-Replay Clock-Skew Window Check (`x-amz-date`)                                           |
|  3. Strict Bucket & Key Sanitizer (Blocks `../`, `\`, null bytes, `_multipart/`, `_versions/`)   |
+------------------------------------------------+-------------------------------------------------+
                                                 |
                       +-------------------------+-------------------------+
                       |                                                   |
                       v                                                   v
+---------------------------------------------+   +------------------------------------------------+
|  STREAMING & MULTIPART ENGINE               |   |  BUCKET IMAGING & CLONING ENGINE (`.asimg`)    |
|  (`src/storage_fs.rs` & `src/s3_xml.rs`)    |   |  (`src/snapshot.rs`)                           |
|  * Single-Pass `PUT` / `GET` / `HEAD`       |   |  * Header: `ASIMG\x01` + 8B Manifest Len (LE)  |
|  * Byte-Range `HTTP 206` (`seek` + slice)   |   |  * JSON Manifest (Keys, Sizes, Unix mtime,     |
|  * Server-Side `CopyObject`                 |   |    per-object `SHA-256` digests & offsets)     |
|  * Parallel `Multipart Upload` staging:     |   |  * Bit-for-bit Restore + `FileTimes` sync      |
|      `<bucket>/_multipart/<uploadId>/`      |   +------------------------------------------------+
|      `part_000001.bin` .. `part_N.bin`      |
+----------------------+----------------------+
                       |
                       v
+--------------------------------------------------------------------------------------------------+
|  CRASH-SAFE ATOMIC COMMIT & VERSIONING PROTOCOL (`FsObjectEngine`)                               |
|                                                                                                  |
|   [Existing Object?] --Yes--> Archive to `<bucket>/_versions/<key>/<uuid7>.ver`(Instant Restore) |
|          |                                                                                       |
|          v                                                                                       |
|   [Write Bytes] ---> `<bucket>/<key>.tmp_<uuid7>` ---> Hardware `fsync()` ---> Atomic OS Rename  |
+------------------------------------------------+-------------------------------------------------+
                                                 |
                                                 v
+--------------------------------------------------------------------------------------------------+
|  UNDERLYING FILESYSTEM / BLOCK STORAGE (`AETHERIAL_S3_DATA_DIR`, Recommended: XFS / NVMe)        |
|                                                                                                  |
|  <data_dir>/                                                                                     |
|   ├── aetherial-storage.pid               (Background daemon PID tracking)                       |
|   ├── sponsors_cache.json                 (Cached remote sponsor feed)                           |
|   └── <bucket-name>/                                                                             |
|        ├── dir/object.bin                 (Committed immutable object)                           |
|        ├── _multipart/<uploadId>/         (In-flight parallel upload chunks)                     |
|        └── _versions/<key>/<uuid7>.ver    (Automatic point-in-time recovery revisions)           |
+--------------------------------------------------------------------------------------------------+
```

### 3. Universal Workload Capabilities

### 3.1 Arbitrary File & Large-Object Handling

* **Multipart Uploads (`CreateMultipartUpload`, `UploadPart`, `CompleteMultipartUpload`, `AbortMultipartUpload`):** Enables reliable, resumable uploads of multi-gigabyte and multi-terabyte files (such as full VM/server snapshots or ML model weights) in parallel chunks.
* **HTTP Byte-Range Reads (`Range: bytes=start-end`):** Allows video players, backup tools, and analytical engines to stream or read specific byte slices of large objects without downloading the entire file.
* **Soft-Delete, Versioning & Point-in-Time Restore:** Optional bucket versioning retains historical revisions of overwritten or deleted objects so any file can be restored to a prior state.

### 3.2 Portable Bucket Imaging & Exact Cloning (`.asimg`)

`aetherial-storage` includes a native **Bucket Imaging Engine** designed for cold backups, air-gapped transfers, and zero-friction migration between servers or providers:

* **Exact Image Creation (`snapshot create`):** Serializes an entire bucket—preserving every object key, exact byte payload, file size, `LastModified` timestamp, custom metadata headers, and cryptographic integrity hashes—into a single portable archive file (`.asimg`, with optional streaming compression).
* **Exact Bucket Cloning (`snapshot restore`):** Restores a `.asimg` file onto another bucket on the same node or a remote `aetherial-storage` server, recreating the exact directory structure, byte sizes, and original timestamps with a final post-restore integrity verification.

### 4. Native Built-In CLI

`aetherial-storage` ships with a full-featured, self-contained CLI inside the single binary—eliminating any dependency on third-party tools like `aws-cli` for administration, data transfer, or disaster recovery.

### 4.1 Service Lifecycle & Server Commands

```bash
# Run in foreground (Ctrl+C triggers clean WAL/stream drain and shutdown)
aetherial-storage server --bind 0.0.0.0:9000 --data-dir ./storage_data

# Background daemon lifecycle (local workstation or server)
aetherial-storage start --bind 0.0.0.0:9000 --data-dir ./storage_data
aetherial-storage status --data-dir ./storage_data
aetherial-storage stop --data-dir ./storage_data

# Install as an OS-managed always-on background service (Linux systemd / Windows Service)
sudo aetherial-storage service install --bind 0.0.0.0:9000 --data-dir /var/lib/aetherial-storage
```

### 4.2 Bucket & Object Management Commands

```bash
# Create and list buckets
aetherial-storage mb server-backups
aetherial-storage ls

# Upload any file (automatically uses parallel multipart for large files)
aetherial-storage put ./vm-snapshot.qcow2 server-backups/2026/vm-snapshot.qcow2

# List objects with exact byte size, timestamp, and checksum
aetherial-storage ls server-backups/2026/

# Download, restore, or delete objects
aetherial-storage get server-backups/2026/vm-snapshot.qcow2 ./restored-vm.qcow2
aetherial-storage restore server-backups/2026/vm-snapshot.qcow2 --version-id <id>
aetherial-storage rm server-backups/2026/vm-snapshot.qcow2
```

### 4.3 Bucket Snapshot Imaging, Cloning & Verification

```bash
# Export an exact bit-for-bit portable image of an entire bucket (preserving dates, sizes, metadata)
aetherial-storage snapshot create server-backups --out ./server-backups-2026-12-13.asimg

# Clone / restore the exact bucket image onto another bucket or remote storage endpoint
aetherial-storage snapshot restore ./server-backups-2026-12-13.asimg --target-bucket server-backups-clone

# Verify checksums across every stored object on disk and inspect live node metrics
aetherial-storage verify --data-dir ./storage_data
aetherial-storage stats --data-dir ./storage_data
```

### 5. S3 API Compatibility Matrix & Configuration

### 5.1 Supported S3 Operations

* **Bucket Operations:** `CreateBucket`, `DeleteBucket`, `HeadBucket`, `ListBuckets`, `ListObjectsV2` (with `prefix`, `delimiter`, `max-keys`, and `continuation-token`).
* **Object Operations:** `PutObject`, `GetObject` (including `Range` byte reads), `HeadObject`, `DeleteObject`, `DeleteObjects` (batch delete), `CopyObject` (server-side copy).
* **Multipart Operations:** `CreateMultipartUpload`, `UploadPart`, `CompleteMultipartUpload`, `AbortMultipartUpload`, `ListParts`.
* **Authentication:** Standard **AWS Signature V4 (`HMAC-SHA256`)** compatible out of the box with `boto3`, `aws-sdk-rust`, `@aws-sdk/client-s3`, `minio-go`, `rclone`, and any S3-compatible backup agent.

### 5.2 Environment Configuration & Capacity Guidelines

* `AETHERIAL_S3_BIND`: Listen interface and port (default: `0.0.0.0:9000`).
* `AETHERIAL_S3_DATA_DIR`: Target directory on any mounted disk or block volume (default: `./s3_data`).
* `AETHERIAL_S3_ACCESS_KEY`: S3 Access Key ID.
* `AETHERIAL_S3_SECRET_KEY`: S3 Secret Access Key.
* **Storage Capacity & Filesystem:** Maximum capacity scales linearly with the underlying mounted volume(s). Formatting high-density volumes with **`XFS`** (or modern `ext4` / `ZFS` / `NTFS`) enables dynamic inode allocation for storing billions of small files alongside multi-terabyte server snapshots.

### 6. Supported Platforms & Container Deployment

### 6.1 Native Cross-Platform Releases

* **Linux:** Static `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` binaries, plus `.deb` and `.rpm` packages.
* **Windows:** Standalone `x86_64-pc-windows-msvc` (`.exe`) and `.msi` installer.
* **macOS:** Universal / `aarch64-apple-darwin` and `x86_64-apple-darwin` binaries, plus Homebrew formula.
* **Package Registry:** Direct source/binary build via `cargo install aetherial-storage`.

### 6.2 Container Deployment (Docker / Podman / Kubernetes)

```bash
docker run -d --name aetherial-storage --restart unless-stopped \
  -p 9000:9000 \
  -v /path/to/storage_volume:/data \
  -e AETHERIAL_S3_DATA_DIR=/data \
  -e AETHERIAL_S3_ACCESS_KEY=your_access_key \
  -e AETHERIAL_S3_SECRET_KEY=your_secret_key \
  ghcr.io/aetherial-online/aetherial-storage:latest
```

---

## Official Sponsors & Design Partners

Ætherial Storage is made possible by our sponsors and commercial licensees. Become a sponsor on [GitHub Sponsors](https://github.com/sponsors/FilippoSecchi) to unlock commercial licensing, priority support, cumulative `AETH` credits, and have your brand featured here and inside the CLI startup banner.

### 🏆 Official Design Partners & Enterprise Sponsors

[Become our first Official Design Partner](https://github.com/sponsors/FilippoSecchi)

### 🏢 Commercial Business & Startup Sponsors

[Become a Commercial Sponsor](https://github.com/sponsors/FilippoSecchi)

👉 **View all Individual Supporters, Believers, Insiders, and One-Time Backers in [BACKERS.md](BACKERS.md).**

Become a sponsor at [GitHub Sponsors](https://github.com/sponsors/FilippoSecchi).

## Dual-Licensing (GNU AGPLv3 + Commercial License)

* **Open-Source Community Edition (`GNU AGPLv3`):** Free to download, inspect, audit, modify, and self-host under the terms of the **GNU Affero General Public License v3.0** (`LICENSE`). Any network-exposed or hosted derivative must disclose its complete corresponding source code under `AGPLv3`.
* **Commercial / OEM License:** Required if you offer Ætherial Storage as a managed cloud/SaaS service without `AGPLv3` source disclosure or embed it in proprietary software. See [COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md) or contact `info@aetherial.online`.
