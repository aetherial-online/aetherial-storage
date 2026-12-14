# Tutorial 09 — Hash Verification, Versioning Restore & Benchmarks

## 1. Verify SHA-256 Integrity Across All Buckets

Scan every stored object on disk, recompute SHA-256 digests, and inspect total object and byte counts:

```bash
aetherial-storage verify
# Or using the alias:
aetherial-storage stats
```

## 2. Automatic Versioning & Point-in-Time Object Restore

Whenever you overwrite (`put`) or delete (`rm`) an object, Ætherial Storage automatically archives the prior version inside `<bucket>/_versions/<key>/`.

1. Accidentally overwrite or delete an object:

   ```bash
   aetherial-storage rm prod-bucket/configs/app.json
   ```

2. Restore the latest archived revision in one command:

   ```bash
   aetherial-storage restore prod-bucket/configs/app.json
   ```

## 3. Run Built-In Disk Throughput Benchmarks

Measure both **durable small-object writes** (`200 x 64 KB` with individual `fsync`) and **large atomic object throughput** (`1 x 32 MB`):

```bash
aetherial-storage bench
```

*(Benchmark temporary objects are automatically cleaned up upon completion.)*