# Tutorial 08 — Bucket Snapshots (`.asimg`) & Cross-Instance Restore

Ætherial Storage packages an entire bucket into a single verifiable `.asimg` archive—preserving object keys, byte sizes, original modification timestamps, and SHA-256 digests.

## 1. Create a Portable `.asimg` Snapshot on Source Server

```bash
AETHERIAL_S3_DATA_DIR=/var/lib/aetherial-storage \
  aetherial-storage snapshot create prod-data ./prod-data-snapshot.asimg
```

## 2. Transfer to a Completely Different Instance

Copy `./prod-data-snapshot.asimg` to the destination machine via `scp`, `rsync`, or USB/air-gapped media:

```bash
scp ./prod-data-snapshot.asimg user@new-server-ip:/tmp/prod-data-snapshot.asimg
```

## 3. Restore & Verify Bit-for-Bit Parity on Destination Server

On the destination server, restore the archive into any target bucket and run `verify`:

```bash
AETHERIAL_S3_DATA_DIR=/var/lib/aetherial-storage \
  aetherial-storage snapshot restore /tmp/prod-data-snapshot.asimg prod-data-restored

AETHERIAL_S3_DATA_DIR=/var/lib/aetherial-storage aetherial-storage verify
```

Every restored object is checked against its recorded SHA-256 hash and receives its original modification timestamp.

## 4. Automate Daily Snapshots via `cron`

Add a daily backup job (`crontab -e`):

```cron
0 2 * * * AETHERIAL_S3_DATA_DIR=/var/lib/aetherial-storage /usr/local/bin/aetherial-storage snapshot create prod-data /backups/prod-data-\$(date +\%F).asimg
```