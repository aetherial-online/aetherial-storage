# Ætherial Storage (`aetherial-storage`)

**Lightweight, Zero-Dependency, S3-Compatible Universal Object Storage & Interactive CLI written in Rust.**

Designed to run effortlessly anywhere—from local development laptops to bare-metal servers, edge appliances, and Docker containers—with zero external database or runtime dependencies.

## Key Capabilities
* **Full S3-Compatible HTTP API**: Bucket management (`CreateBucket`, `DeleteBucket`, `ListBuckets`, `ListObjectsV2`), atomic object operations (`PutObject`, `GetObject`, `HeadObject`, `DeleteObject`), **Server-Side `CopyObject`**, **HTTP Byte-Range (`206 Partial Content`)**, and **Multipart Upload** (`CreateMultipartUpload`, `UploadPart`, `CompleteMultipartUpload`, `AbortMultipartUpload`).
* **AWS Signature V4 Authentication**: Built-in HMAC-SHA256 request verification (`AWS4-HMAC-SHA256`).
* **Automatic Versioning & Restore**: Every overwritten or deleted object is archived automatically and recoverable with a single command (`restore <bucket>/<key>`).
* **Portable Bucket Imaging & Exact Cloning (`.asimg`)**: Export entire buckets into single verifiable `.asimg` archives (`snapshot create`) and clone them bit-for-bit across machines preserving keys, sizes, modification timestamps, and SHA-256 digests (`snapshot restore`).
* **Unified Interactive Console (`cli`)**: Run `aetherial-storage cli` for an interactive terminal prompt with ASCII banner, sponsor credits, live diagnostics (`verify`, `stats`, `bench`), and daemon lifecycle controls (`start`, `stop`, `status`, `service install`).

## Documentation
* [Getting Started & End-to-End Walkthrough](docs/GETTING_STARTED.md)
* [Complete CLI Reference](docs/CLI_REFERENCE.md)
* [Bucket Imaging & Exact Cloning (`.asimg`)](docs/BUCKET_IMAGING.md)
* [Production Deployment & `systemd` Guide](docs/PRODUCTION_DEPLOY.md)

## Quick Start
```bash
# Start the foreground S3-compatible server on 127.0.0.1:9000
aetherial-storage server

# Or launch the interactive console
aetherial-storage cli
```

## Official Sponsors & Design Partners
Support the development of open-source Ætherial infrastructure via [GitHub Sponsors](https://github.com). Active sponsors can also be displayed directly in the CLI startup banner via `SPONSORS.json`.

## License
Licensed under the **Apache License 2.0**. See [LICENSE](LICENSE) for details.
