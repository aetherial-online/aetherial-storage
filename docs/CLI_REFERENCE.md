# CLI Reference (`aetherial-storage`)

Every command can be executed either directly from your system shell (`aetherial-storage <command>`) or inside the interactive REPL console (`aetherial-storage cli`).

## 1. Console & Help Commands

* `cli`: Opens the interactive terminal console with banner, sponsor credits, and command prompt.
* `help` / `list`: Displays the full list of supported commands and usage syntax.
* `sponsors`: Prints active Sponsors and Design Partners loaded from `SPONSORS.json`.
* `exit` / `quit`: Exits the interactive console cleanly.

## 2. Server & Process Lifecycle

* `server`: Starts the S3-compatible HTTP server in the foreground.
* `start`: Spawns the storage server as a detached background daemon and writes `aetherial-storage.pid`.
* `status`: Checks whether the background daemon is running and prints the active data directory.
* `stop`: Sends a termination signal to the background daemon and cleans up its PID file.
* `service install`: Outputs a ready-to-use `systemd` service unit configuration for always-on Linux deployments.

## 3. Bucket & Object Operations

* `mb <bucket>`: Creates a new storage bucket (lowercase alphanumeric, `-`, and `.`, up to 63 chars).
* `rb <bucket>`: Deletes an empty bucket (automatically cleans up internal multipart/versioning metadata).
* `ls [bucket]`: Lists all buckets when called without arguments, or lists all objects with byte size and ISO timestamp inside `<bucket>`.
* `put <src_file> <bucket>/<key>`: Uploads any local file atomically (`.tmp` -> `fsync` -> atomic rename) and archives any previous version.
* `get <bucket>/<key> <dst_file>`: Downloads an object from `<bucket>/<key>` to a local file path.
* `rm <bucket>/<key>`: Removes an object while archiving its previous state inside `_versions/`.
* `restore <bucket>/<key>`: Restores the most recently overwritten or deleted version of an object.

## 4. Snapshots, Diagnostics & Benchmarks

* `snapshot create <bucket> <out.asimg>`: Exports an entire bucket into a portable `.asimg` image preserving keys, byte sizes, timestamps, and SHA-256 hashes.
* `snapshot restore <in.asimg> <target_bucket>`: Clones a `.asimg` image into `<target_bucket>`, verifying every SHA-256 hash and restoring original file modification times.
* `verify` / `stats`: Scans every bucket and object on disk, verifies SHA-256 integrity, and prints total object and byte counts.
* `bench`: Executes a built-in write throughput benchmark (`500 x 64 KB` atomic object writes) and reports elapsed milliseconds and `MB/s`.
