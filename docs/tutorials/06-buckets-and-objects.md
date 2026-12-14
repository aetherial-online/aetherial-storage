# Tutorial 06 — Creating, Updating & Managing Buckets and Objects

Learn how to organize buckets, upload files atomically, update existing keys, download objects, and clean up storage using the built-in CLI.

## 1. Create and List Buckets

Bucket names must use lowercase letters, numbers, hyphens (`-`), or dots (`.`), up to 63 characters:
```bash
aetherial-storage mb media-assets
aetherial-storage mb server-backups
aetherial-storage ls
```

## 2. Upload & Update Objects Atomically

Every `put` writes to a staging file, flushes to disk (`fsync`), and renames atomically:

```bash
# Upload into nested virtual folders
aetherial-storage put ./report.pdf media-assets/2026/q4/report.pdf

# Overwriting an existing key automatically archives the previous revision
aetherial-storage put ./report-v2.pdf media-assets/2026/q4/report.pdf
```

## 3. Inspect, Download & Remove Objects

```bash
# List all objects inside a bucket with byte size and ISO timestamp
aetherial-storage ls media-assets

# Download an object to local disk
aetherial-storage get media-assets/2026/q4/report.pdf ./downloaded-report.pdf

# Delete an object (retains historical revision in _versions/)
aetherial-storage rm media-assets/2026/q4/report.pdf

# Remove an empty bucket
aetherial-storage rb server-backups
```
