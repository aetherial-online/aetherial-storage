use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

const MAGIC: &[u8; 6] = b"ASIMG\x01";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotEntry {
    pub key: String,
    pub size: u64,
    pub modified_unix_sec: i64,
    pub sha256_hex: String,
    pub offset: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotManifest {
    pub source_bucket: String,
    pub total_objects: usize,
    pub total_bytes: u64,
    pub entries: Vec<SnapshotEntry>,
}

pub fn create_bucket_snapshot(
    data_dir: &Path,
    bucket: &str,
    out_file: &Path,
) -> Result<SnapshotManifest, String> {
    let bucket_dir = data_dir.join(bucket);
    if !bucket_dir.is_dir() {
        return Err(format!("Bucket '{}' does not exist", bucket));
    }
    let mut files = Vec::new();
    collect_files(&bucket_dir, &bucket_dir, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut entries = Vec::new();
    let mut payloads = Vec::new();
    let mut current_offset = 0u64;
    for (rel_key, full_path) in files {
        let bytes = fs::read(&full_path).map_err(|e| e.to_string())?;
        let meta = fs::metadata(&full_path).map_err(|e| e.to_string())?;
        let mod_sec = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let mut h = Sha256::new();
        h.update(&bytes);
        let size = bytes.len() as u64;
        entries.push(SnapshotEntry {
            key: rel_key,
            size,
            modified_unix_sec: mod_sec,
            sha256_hex: hex::encode(h.finalize()),
            offset: current_offset,
        });
        current_offset += size;
        payloads.push(bytes);
    }
    let manifest = SnapshotManifest {
        source_bucket: bucket.to_string(),
        total_objects: entries.len(),
        total_bytes: current_offset,
        entries,
    };
    let m_json = serde_json::to_vec(&manifest).map_err(|e| e.to_string())?;
    let mut out = fs::File::create(out_file).map_err(|e| e.to_string())?;
    out.write_all(MAGIC).map_err(|e| e.to_string())?;
    out.write_all(&(m_json.len() as u64).to_le_bytes())
        .map_err(|e| e.to_string())?;
    out.write_all(&m_json).map_err(|e| e.to_string())?;
    for chunk in payloads {
        out.write_all(&chunk).map_err(|e| e.to_string())?;
    }
    let _ = out.sync_all();
    Ok(manifest)
}

pub fn restore_bucket_snapshot(
    image_file: &Path,
    data_dir: &Path,
    target_bucket: &str,
) -> Result<SnapshotManifest, String> {
    let mut f = fs::File::open(image_file).map_err(|e| e.to_string())?;
    let mut magic = [0u8; 6];
    f.read_exact(&mut magic).map_err(|e| e.to_string())?;
    if &magic != MAGIC {
        return Err("Invalid .asimg magic header".into());
    }
    let mut len_buf = [0u8; 8];
    f.read_exact(&mut len_buf).map_err(|e| e.to_string())?;
    let mut m_bytes = vec![0u8; u64::from_le_bytes(len_buf) as usize];
    f.read_exact(&mut m_bytes).map_err(|e| e.to_string())?;
    let manifest: SnapshotManifest = serde_json::from_slice(&m_bytes).map_err(|e| e.to_string())?;
    let target_dir = data_dir.join(target_bucket);
    fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
    for entry in &manifest.entries {
        let mut buf = vec![0u8; entry.size as usize];
        f.read_exact(&mut buf).map_err(|e| e.to_string())?;
        let mut h = Sha256::new();
        h.update(&buf);
        if hex::encode(h.finalize()) != entry.sha256_hex {
            return Err(format!("Checksum mismatch on '{}'", entry.key));
        }
        let dst = target_dir.join(&entry.key);
        if let Some(p) = dst.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        fs::write(&dst, &buf).map_err(|e| e.to_string())?;
        if entry.modified_unix_sec > 0 {
            let st = UNIX_EPOCH + Duration::from_secs(entry.modified_unix_sec as u64);
            if let Ok(file) = fs::File::options().write(true).open(&dst) {
                let _ = file.set_times(fs::FileTimes::new().set_modified(st));
            }
        }
    }
    Ok(manifest)
}

fn collect_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(String, std::path::PathBuf)>,
) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Some(n) = p.file_name().and_then(|s| s.to_str())
                && (n == "_multipart" || n == "_versions")
            {
                continue;
            }
            collect_files(root, &p, out)?;
        } else if let Ok(rel) = p.strip_prefix(root) {
            let key = rel.to_string_lossy().replace('\\', "/");
            if !key.contains(".tmp_") {
                out.push((key, p));
            }
        }
    }
    Ok(())
}
