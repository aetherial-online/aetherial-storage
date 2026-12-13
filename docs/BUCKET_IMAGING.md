# Bucket Imaging & Exact Cloning (`.asimg`)

Ætherial Storage includes a native, self-contained **Bucket Imaging Engine** that packages an entire bucket into a single portable `.asimg` file—preserving exact object keys, byte sizes, original modification timestamps, and SHA-256 checksums.

## 1. Exporting a Bucket Image
```bash
aetherial-storage snapshot create prod-assets ./prod-assets-2026-12-13.asimg
```
This scans all objects in `prod-assets`, computes individual SHA-256 digests, writes the `ASIMG\x01` binary header and JSON manifest, and flushes all payloads atomically to `./prod-assets-2026-12-13.asimg`.

## 2. Cloning / Restoring onto Another Bucket or Server
Copy the `.asimg` file to any machine (local workstation, air-gapped server, or new cloud node) and restore it into any target bucket:
```bash
aetherial-storage snapshot restore ./prod-assets-2026-12-13.asimg prod-assets-clone
```
During restore, every object is verified against its recorded SHA-256 digest before being written, and original modification timestamps are restored at the filesystem level.
