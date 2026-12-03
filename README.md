# Ætherial Storage (`aetherial-storage`)

[![CI](https://github.com/aetherial-online/aetherial-storage/actions/workflows/ci.yml/badge.svg)](https://github.com/aetherial-online/aetherial-storage/actions/workflows/ci.yml)
[![License: AGPL v3](https://badgen.net/badge/License/AGPLv3/blue)](./LICENSE)
[![Commercial License](https://badgen.net/badge/Commercial/Available/purple)](./COMMERCIAL_LICENSE.md)
[![Core: Rust](https://badgen.net/badge/Core/Rust/red)](https://rust-lang.org)
[![Sponsor](https://badgen.net/badge/Sponsor/GitHub/black?icon=github)](https://github.com/aetherial-online/aetherial-storage)

---

## Lightweight, Pure-Rust S3-Compatible Object Storage

**Ætherial Storage** is a fast, dependency-free, S3-compatible object storage written in 100% safe Rust. Built as a clean drop-in replacement for local development, edge servers, and self-hosted workloads following MinIO's Docker image deprecation.

---


---

## Table of Contents

1. [Why This Project Exists](#why-this-project-exists)
2. [How It Works (Core Primitives)](#how-it-works-core-primitives)
3. [Features](#features)
3. [Real-World Use Cases](#real-world-use-cases)
4. [Build & Installation](#build--installation)
<!-- 5. [Quick-Start Usage (Rust, Python, Node.js, WASM)](#quick-start-usage)
6. [Security Boundaries & Threat Model](#security-boundaries--threat-model) -->
5. [Licensing & Commercial Use](#licensing--commercial-use)
6. [Support & Sponsorships](#support--sponsorships)

---

## Why This Project Exists

Designed to bypass the resource overhead of heavy JVM/Go clusters or deprecated Docker alternatives, Ætherial Storage operates as a single memory-safe binary starting in milliseconds with minimal idle RAM usage and no external metadata database requirements.

---

## How It Works (Core Primitives)

1. **AWS Signature V4 Authentication (`HMAC-SHA256`):** Out-of-the-box compatibility with standard tools like `aws-cli`, `boto3`, and `object_store`.
2. **Async HTTP Core (`Axum + Tokio`):** High-throughput, non-blocking request handling.
3. **Crash-Safe Atomic Commits:** Uses temporary staging files with atomic POSIX/NTFS renames to prevent partial reads or data corruption.
4. **Database-Free Filesystem Layout:** • Maps buckets and keys directly onto local or mounted NVMe/SSD block storage.

---

## Features

- **100% Memory-Safe Rust:** Zero garbage collection pauses, tiny memory footprint (< 15 MB RAM idle).
- **AWS Signature V4 Authentication:** Works out-of-the-box with `aws-cli`, `boto3`, `aws-sdk-rust`, and `object_store`.
- **Atomic Writes & Path Traversal Protection:** Crash-safe temporary-file-and-rename commits with strict path sanitization.
- **Single Binary or Docker:** Deploy anywhere in seconds.

---

## Real-World Use Cases

* **Local Development & CI/CD:** Instant MinIO replacement via Docker Compose.
* **Bare-Metal & Cloud Backends:** High-throughput object storage over NVMe or cloud block volumes (see Deployment & Block Storage Guides).
* **Edge & Air-Gapped Deployments:** Single static binary with zero runtime dependencies.
* **Primary Storage for Hercules:** Acts as an S3 target for encrypted .hercules shards.

---

## Build & Installation

### Prerequisites

**Rust Toolchain (`1.75+`):** Install via [rustup.rs](https://rustup.rs)

### 1. Docker Compose (Fastest)

```bash
git clone https://github.com/aetherial-online/aetherial-storage
cd aetherial-storage
docker compose up -d
```

### 2. Build From Source (Rust)

```bash
git clone https://github.com
cd aetherial-storage
cargo build --release
./target/release/aetherial-storage
```

### Configuration Environment Variables

* **AETHERIAL_S3_BIND** - Bind address and port (default: 0.0.0.0:9000)
* **AETHERIAL_S3_DATA_DIR** - Storage directory path (default: ./s3_data)
* **AETHERIAL_S3_ACCESS_KEY** - S3 Access Key ID (default: aetherialadmin)
* **AETHERIAL_S3_SECRET_KEY** - S3 Secret Access Key (default: aetherialsecret)

---

## Licensing & Commercial Use

`aetherial-storage` is dual-licensed:

* **Open Source (`AGPL-3.0-only`):** Free for open-source projects, academic research, and personal non-commercial testing. Under AGPLv3, if you run this library over a network (including commercial SaaS backends or serverless APIs), you must release the complete source code of your application under AGPLv3.
* **Commercial License (Proprietary / Closed-Source SaaS):** Allows you to embed `aetherial-storage` inside proprietary products and commercial SaaS platforms **without** open-sourcing your codebase. See [`COMMERCIAL_LICENSE.md`](./COMMERCIAL_LICENSE.md) or contact `licensing@aetherial.online`.

---

## Support & Sponsorships

* ❤️ **Sponsor on GitHub:** Click the **Sponsor** button at the top of this repository (`https://github.com/aetherial-online/aetherial-storage`) — Commercial Sponsor tiers automatically include a proprietary license.
<!-- * 🚀 **Need Full-Stack Scale-to-Zero Database Isolation?** `aetherial-storage` was extracted from **[Aetherial](https://aetherial.online)** — our stateless, zero-knowledge storage fabric that hydrates physically isolated, `AES-256-GCM` encrypted tenant databases in `<2ms` (`0 MB` idle RAM) and supports `1ms` GDPR crypto-shredding. -->
