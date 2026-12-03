use crate::s3_xml::ObjectEntryMeta;
use chrono::{DateTime, Utc};
use md5::{Digest, Md5};
use std::path::{Component, Path, PathBuf};
use tokio::fs;

pub struct FsObjectEngine {
    root: PathBuf,
}

impl FsObjectEngine {
    pub fn new(root: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    fn safe_bucket_path(&self, bucket: &str) -> Result<PathBuf, &'static str> {
        if bucket.is_empty()
            || bucket.len() > 63
            || !bucket
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
        {
            return Err("InvalidBucketName");
        }
        Ok(self.root.join(bucket))
    }

    fn safe_object_path(&self, bucket: &str, key: &str) -> Result<PathBuf, &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        if key.is_empty() || key.len() > 1024 {
            return Err("InvalidKey");
        }
        let rel = Path::new(key);
        for comp in rel.components() {
            if matches!(
                comp,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            ) {
                return Err("PathTraversalBlocked");
            }
        }
        Ok(b_path.join(rel))
    }

    pub async fn create_bucket(&self, bucket: &str) -> Result<(), &'static str> {
        let path = self.safe_bucket_path(bucket)?;
        fs::create_dir_all(path).await.map_err(|_| "InternalError")
    }

    pub async fn delete_bucket(&self, bucket: &str) -> Result<(), &'static str> {
        let path = self.safe_bucket_path(bucket)?;
        if !path.exists() {
            return Err("NoSuchBucket");
        }
        fs::remove_dir(path).await.map_err(|_| "BucketNotEmpty")
    }

    pub async fn list_buckets(&self) -> Result<Vec<String>, &'static str> {
        let mut out = Vec::new();
        let mut dir = fs::read_dir(&self.root)
            .await
            .map_err(|_| "InternalError")?;
        while let Ok(Some(entry)) = dir.next_entry().await {
            if entry.file_type().await.map(|t| t.is_dir()).unwrap_or(false)
                && let Some(name) = entry.file_name().to_str()
            {
                out.push(name.to_string());
            }
        }
        out.sort();
        Ok(out)
    }

    pub async fn put_object(
        &self,
        bucket: &str,
        key: &str,
        bytes: &[u8],
    ) -> Result<String, &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        if !b_path.exists() {
            return Err("NoSuchBucket");
        }
        let obj_path = self.safe_object_path(bucket, key)?;
        if let Some(parent) = obj_path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|_| "InternalError")?;
        }

        let mut hasher = Md5::new();
        hasher.update(bytes);
        let etag = hex::encode(hasher.finalize());

        // Scrittura atomica tramite file temporaneo + rename
        let tmp_path = obj_path.with_extension("tmp_aetherial");
        fs::write(&tmp_path, bytes)
            .await
            .map_err(|_| "InternalError")?;
        fs::rename(&tmp_path, &obj_path)
            .await
            .map_err(|_| "InternalError")?;

        Ok(etag)
    }

    pub async fn get_object(
        &self,
        bucket: &str,
        key: &str,
    ) -> Result<(Vec<u8>, String), &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        if !b_path.exists() {
            return Err("NoSuchBucket");
        }
        let obj_path = self.safe_object_path(bucket, key)?;
        let data = fs::read(&obj_path).await.map_err(|_| "NoSuchKey")?;

        let mut hasher = Md5::new();
        hasher.update(&data);
        let etag = hex::encode(hasher.finalize());
        Ok((data, etag))
    }

    pub async fn head_object(
        &self,
        bucket: &str,
        key: &str,
    ) -> Result<(u64, String), &'static str> {
        let (data, etag) = self.get_object(bucket, key).await?;
        Ok((data.len() as u64, etag))
    }

    pub async fn delete_object(&self, bucket: &str, key: &str) -> Result<(), &'static str> {
        let obj_path = self.safe_object_path(bucket, key)?;
        if obj_path.exists() {
            fs::remove_file(obj_path)
                .await
                .map_err(|_| "InternalError")?;
        }
        Ok(())
    }

    pub async fn list_objects(
        &self,
        bucket: &str,
        prefix: &str,
    ) -> Result<Vec<ObjectEntryMeta>, &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        if !b_path.exists() {
            return Err("NoSuchBucket");
        }
        let mut results = Vec::new();
        collect_recursive(&b_path, &b_path, prefix, &mut results).await;
        results.sort_by(|a, b| a.key.cmp(&b.key));
        Ok(results)
    }
}

async fn collect_recursive(
    root: &Path,
    current: &Path,
    prefix: &str,
    out: &mut Vec<ObjectEntryMeta>,
) {
    let Ok(mut rd) = fs::read_dir(current).await else {
        return;
    };
    while let Ok(Some(entry)) = rd.next_entry().await {
        let path = entry.path();
        if entry.file_type().await.map(|t| t.is_dir()).unwrap_or(false) {
            Box::pin(collect_recursive(root, &path, prefix, out)).await;
        } else if let Ok(rel) = path.strip_prefix(root) {
            let key = rel.to_string_lossy().replace('\\', "/");
            if key.ends_with(".tmp_aetherial") || !key.starts_with(prefix) {
                continue;
            }
            if let Ok(meta) = entry.metadata().await {
                let modified: DateTime<Utc> = meta
                    .modified()
                    .map(DateTime::<Utc>::from)
                    .unwrap_or_else(|_| Utc::now());
                out.push(ObjectEntryMeta {
                    key,
                    size: meta.len(),
                    last_modified_iso: modified.to_rfc3339(),
                    etag: format!("{:x}", meta.len()),
                });
            }
        }
    }
}
