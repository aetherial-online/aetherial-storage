# Ætherial Storage (`aetherial-storage`)

[![CI](https://github.com/aetherial-online/aetherial-storage/actions/workflows/ci.yml/badge.svg)](https://github.com/aetherial-online/aetherial-storage/actions/workflows/ci.yml)
[![License: AGPL v3](https://badgen.net/badge/License/AGPLv3/blue)](./LICENSE)
[![Commercial License](https://badgen.net/badge/Commercial/Available/purple)](./COMMERCIAL_LICENSE.md)
[![Core: Rust](https://badgen.net/badge/Core/Rust/red)](https://rust-lang.org)
[![Sponsor](https://badgen.net/badge/Sponsor/GitHub/black?icon=github)](https://github.com/aetherial-online/aetherial-storage)

---

## Lightweight, Pure-Rust S3-Compatible Object Storage

**Ætherial Storage** is a fast, dependency-free, S3-compatible object storage server written in 100% safe Rust. Built as a clean drop-in replacement for local development, edge servers, and self-hosted workloads following MinIO's Docker image deprecation.

---

## Features

- **100% Memory-Safe Rust:** Zero garbage collection pauses, tiny memory footprint (< 15 MB RAM idle).
- **AWS Signature V4 Authentication:** Works out-of-the-box with `aws-cli`, `boto3`, `aws-sdk-rust`, and `object_store`.
- **Atomic Writes & Path Traversal Protection:** Crash-safe temporary-file-and-rename commits with strict path sanitization.
- **Single Binary or Docker:** Deploy anywhere in seconds.

## Quickstart (Docker Compose)

```bash
docker compose up -d
```

## Quickstart (AWS CLI / Python `boto3`)

```bash
export AWS_ACCESS_KEY_ID=aetherialadmin
export AWS_SECRET_ACCESS_KEY=aetherialsecret
export AWS_DEFAULT_REGION=us-east-1

# Create a bucket
aws --endpoint-url http://localhost:9000 s3 mb s3://my-bucket

# Upload & download objects
aws --endpoint-url http://localhost:9000 s3 cp ./hello.txt s3://my-bucket/hello.txt
aws --endpoint-url http://localhost:9000 s3 ls s3://my-bucket/
```

## License

Apache-2.0 — Built by [Ætherial](https://aetherial.online) (creators of **Hercules**, the Zero-Knowledge Multi-Model Data & AI Engine).
