# Why Ætherial Storage? (Features & Comparison)

**Ætherial Storage** is built for engineers, DevOps teams, and AI pipelines that need a **fast, deterministic, S3-compatible object store** without the operational weight of distributed clusters or JVM/Go runtimes.

## What Makes It Stand Out
* **Single Static Binary (< 10 MB RAM idle)**: Zero external databases, zero metadata daemons, zero config sprawl. Starts in **< 5 milliseconds**.
* **Crash-Safe Atomic Writes**: Every `PutObject` writes to a temporary file, flushes via `fsync`, and atomically renames into place—guaranteeing zero partial or corrupted objects on power loss.
* **Built-In Versioning & Instant Restore**: Overwriting or deleting an object automatically archives its previous state (`_versions/`). Recover any file in one command (`restore <bucket>/<key>`) without configuring complex lifecycle rules.
* **Portable Bucket Imaging (`.asimg`)**: Package an entire bucket—including keys, byte sizes, original modification timestamps, and SHA-256 checksums—into a single `.asimg` file (`snapshot create`) and clone it bit-for-bit to any server (`snapshot restore`).
* **Unified Server + Interactive CLI (`cli`)**: Manage buckets, run integrity audits (`verify`), benchmark disk throughput (`bench`), and control background daemons from a single executable.

## Quick Comparison

| Capability | Ætherial Storage | Traditional S3 Servers (e.g., MinIO) |
| :--- | :--- | :--- |
| **Deployment Footprint** | 1 static Rust binary (~8 MB) | Heavy runtime + multi-process overhead |
| **Cold Start Time** | **< 5 ms** | Seconds |
| **Portable Bucket Cloning** | Native `.asimg` single-file image | Requires external sync tools (`mc mirror`) |
| **Zero-Config Object Restore** | Built-in (`restore <bucket>/<key>`) | Requires explicit bucket versioning setup |
| **Interactive Console & Bench** | Built into the main binary (`cli`) | Separate client binary required |
