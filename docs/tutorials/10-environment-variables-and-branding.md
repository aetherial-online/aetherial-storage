# Tutorial 10 — Environment Variables & Custom Sponsor Branding

## 1. Environment Variables Reference (`AETHERIAL_S3_*`)

| Variable | Default | Purpose |
| :--- | :--- | :--- |
| `AETHERIAL_S3_BIND` | `0.0.0.0:9000` | IP interface and TCP port for the S3 HTTP server (`127.0.0.1:9000` when behind Caddy/Nginx). |
| `AETHERIAL_S3_DATA_DIR` | `./s3_data` | Root directory on disk/block storage where buckets, `.versions`, and PID files reside. |
| `AETHERIAL_S3_ACCESS_KEY` | `aetherialadmin` | S3 Access Key ID verified by AWS Signature V4 (`HMAC-SHA256`). |
| `AETHERIAL_S3_SECRET_KEY` | `aetherialsecret` | S3 Secret Access Key used to sign and verify incoming S3 requests. |

## 2. Generating Strong Production Credentials

Generate cryptographically random keys on Linux/macOS:

```bash
export AETHERIAL_S3_ACCESS_KEY="aeth_\$(openssl rand -hex 12)"
export AETHERIAL_S3_SECRET_KEY="\$(openssl rand -hex 32)"
```
