# Ætherial Storage (`aetherial-storage`)

**Lightweight, Zero-Dependency, S3-Compatible Universal Object Storage & Interactive CLI written in Rust.**

See [FEATURES.md](FEATURES.md) for a full architectural comparison against traditional S3 servers.

## One-Line Install

### Linux / macOS

```bash
curl -fsSL https://https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.sh | sh
```

### Windows (PowerShell)

```powershell
irm https://https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.ps1 | iex
```

### Docker (Official GHCR Image)

```bash
docker run -d --name aetherial-storage -p 9000:9000 -v ./s3_data:/data ghcr.io/aetherial-online/aetherial-storage:latest
```

## Quick Start

```bash
# Start foreground S3 server on 127.0.0.1:9000
aetherial-storage server

# Launch interactive console with live sponsor feed & diagnostics
aetherial-storage cli
```

## Documentation

* [Why Ætherial Storage? (Features & Comparison)](FEATURES.md)
* [Getting Started & End-to-End Walkthrough](docs/GETTING_STARTED.md)
* [Complete CLI Reference](docs/CLI_REFERENCE.md)
* [Bucket Imaging & Exact Cloning (`.asimg`)](docs/BUCKET_IMAGING.md)
* [Step-by-Step Guide: Local, Docker, Server & Cloud VPC](docs/DEPLOYMENT_ENVIRONMENTS.md)
* [Production Deployment & `systemd` Guide](docs/PRODUCTION_DEPLOY.md)

## Official Sponsors & Design Partners

Sponsors listed in [`SPONSORS.json`](SPONSORS.json) appear dynamically on the CLI startup banner across all installations. Become a sponsor at [GitHub Sponsors](https://github.com/sponsors/FilippoSecchi).

## Dual-Licensing (GNU AGPLv3 + Commercial License)

* **Open-Source Community Edition (`GNU AGPLv3`):** Free to download, inspect, audit, modify, and self-host under the terms of the **GNU Affero General Public License v3.0** (`LICENSE`). Any network-exposed or hosted derivative must disclose its complete corresponding source code under `AGPLv3`.
* **Commercial / OEM License:** Required if you offer Ætherial Storage as a managed cloud/SaaS service without `AGPLv3` source disclosure or embed it in proprietary software. See [COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md) or contact `info@aetherial.online`.

