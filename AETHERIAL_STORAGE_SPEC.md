# Ætherial Storage (`aetherial-storage`) — Universal Architecture & Specification

**Ætherial Storage** (`aetherial-storage`) is a standalone, zero-dependency, **S3-compatible object storage engine** engineered to run on any operating system, bare-metal server, virtual machine, edge node, or cloud provider.

Designed as an independent, universal storage product, it requires **no external metadata databases**, consumes **less than 15 MB of RAM at idle**, ships with its own **integrated CLI**, and handles **any type of binary payload**—from multi-gigabyte server disk snapshots and AI model weights to media assets, backups, documents, and encrypted shards.

---

## 1. Core Design Philosophy

* **100% Provider-Agnostic:** Runs identically on any Linux, Windows, or macOS machine—whether on a local workstation, an air-gapped bare-metal server, a private VPC, or any cloud provider.
* **Zero External Dependencies:** A single self-contained static executable. No JVM, no Go runtime, no external consensus cluster, and no metadata database (`etcd`, `PostgreSQL`, or `Cassandra`) to maintain.
* **Payload-Agnostic Universal Storage:** Treats every object as an immutable, arbitrary byte stream. Stores server disk images (`.img`, `.qcow2`, `.raw`), compressed archives (`.tar.zst`, `.zip`), AI/ML checkpoints (`.safetensors`, `.onnx`), media files (`4K` video, audio, 3D assets), documents (`.pdf`, `.parquet`), and opaque containers (`.aetherial`, `.hercules`) with identical reliability.
* **Full Self-Management via Built-In CLI:** Manages service lifecycle, buckets, objects, integrity audits, and full bucket cloning directly from the native `aetherial-storage` binary without requiring third-party CLI tools.

---

## 2. System Architecture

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

---

## 3. Universal Workload Capabilities

### 3.1 Arbitrary File & Large-Object Handling

* **Multipart Uploads (`CreateMultipartUpload`, `UploadPart`, `CompleteMultipartUpload`, `AbortMultipartUpload`):** Enables reliable, resumable uploads of multi-gigabyte and multi-terabyte files (such as full VM/server snapshots or ML model weights) in parallel chunks.
* **HTTP Byte-Range Reads (`Range: bytes=start-end`):** Allows video players, backup tools, and analytical engines to stream or read specific byte slices of large objects without downloading the entire file.
* **Soft-Delete, Versioning & Point-in-Time Restore:** Optional bucket versioning retains historical revisions of overwritten or deleted objects so any file can be restored to a prior state.

### 3.2 Portable Bucket Imaging & Exact Cloning (`.asimg`)

`aetherial-storage` includes a native **Bucket Imaging Engine** designed for cold backups, air-gapped transfers, and zero-friction migration between servers or providers:

* **Exact Image Creation (`snapshot create`):** Serializes an entire bucket—preserving every object key, exact byte payload, file size, `LastModified` timestamp, custom metadata headers, and cryptographic integrity hashes—into a single portable archive file (`.asimg`, with optional streaming compression).
* **Exact Bucket Cloning (`snapshot restore`):** Restores a `.asimg` file onto another bucket on the same node or a remote `aetherial-storage` server, recreating the exact directory structure, byte sizes, and original timestamps with a final post-restore integrity verification.

---

## 4. Native Built-In CLI (`aetherial-storage`)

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

---

## 5. S3 API Compatibility Matrix & Configuration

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

---

## 6. Supported Platforms & Container Deployment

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

## 7. Verification Suite, Benchmarks & Release Roadmap

### 7.1 Verification Test Matrix

1. **T1 — Universal Payload Integrity:** Verifies bit-for-bit SHA-256 / BLAKE3 identity across small metadata files (`1 KB`), documents, media assets, and large multipart uploads (`10 GB+`).
2. **T2 — Bucket Image & Clone Parity:** Exports a multi-directory bucket to `.asimg`, restores it to a new bucket, and asserts 100% equality of object keys, byte sizes, `LastModified` timestamps, and hashes.
3. **T3 — Crash-Safe Atomic Durability:** Simulates abrupt process termination (`SIGKILL`) mid-upload across 10,000 concurrent writes; verifies zero partial or corrupted objects on disk.
4. **T4 — Security & Traversal Hardening:** Blocks `../` path traversal, malformed signatures, and expired replay headers.
5. **T5 — S3 Interoperability:** Runs full conformance checks against standard S3 SDKs (`Python`, `Node.js`, `Rust`, `Go`) and `rclone`.

### 7.2 Release Roadmap

* **Phase 1 (Core & S3 Engine):** Complete S3 SigV4 HTTP core, streaming `PUT`/`GET`/`Range`, multipart uploads, and atomic commit engine.
* **Phase 2 (Native CLI & Bucket Imaging):** Implement integrated CLI commands (`start`/`stop`/`service install`, `mb`/`put`/`get`/`ls`/`rm`, `verify`, and `.asimg` `snapshot create`/`restore`).
* **Phase 3 (Cross-Platform Releases & Docs):** Publish static binaries (`Linux`, `Windows`, `macOS`), `.deb`/`.rpm`/`.msi`, multi-arch Docker image, `crates.io` release, and public S3 benchmark results.
