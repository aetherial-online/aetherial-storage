use crate::s3_xml::ObjectEntryMeta;
use chrono::{DateTime, Utc};
use md5::{Digest, Md5};
use std::path::{Component, Path, PathBuf};
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use uuid::Uuid;

pub struct FsObjectEngine {
    pub root: PathBuf,
}

impl FsObjectEngine {
    pub fn new(root: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn safe_bucket_path(&self, bucket: &str) -> Result<PathBuf, &'static str> {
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

    pub fn safe_object_path(&self, bucket: &str, key: &str) -> Result<PathBuf, &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        if key.is_empty()
            || key.len() > 1024
            || key.starts_with("_multipart/")
            || key.starts_with("_versions/")
        {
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
        let _ = fs::remove_dir_all(path.join("_multipart")).await;
        let _ = fs::remove_dir_all(path.join("_versions")).await;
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

    async fn archive_existing_version(&self, bucket: &str, key: &str, obj_path: &Path) {
        if !obj_path.exists() {
            return;
        }
        if let Ok(b_path) = self.safe_bucket_path(bucket) {
            let ver_dir = b_path.join("_versions").join(key);
            if fs::create_dir_all(&ver_dir).await.is_ok() {
                let ver_name = format!("{}.ver", Uuid::now_v7().simple());
                let _ = fs::copy(obj_path, ver_dir.join(ver_name)).await;
            }
        }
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
        self.archive_existing_version(bucket, key, &obj_path).await;

        let mut hasher = Md5::new();
        hasher.update(bytes);
        let etag = hex::encode(hasher.finalize());

        let tmp_path = obj_path.with_extension(format!("tmp_{}", Uuid::now_v7().simple()));
        let mut f = fs::File::create(&tmp_path)
            .await
            .map_err(|_| "InternalError")?;
        f.write_all(bytes).await.map_err(|_| "InternalError")?;
        let _ = f.sync_all().await;
        drop(f);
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

    pub async fn get_object_range(
        &self,
        bucket: &str,
        key: &str,
        start: u64,
        end_inclusive: Option<u64>,
    ) -> Result<(Vec<u8>, u64, u64, u64), &'static str> {
        let obj_path = self.safe_object_path(bucket, key)?;
        let meta = fs::metadata(&obj_path).await.map_err(|_| "NoSuchKey")?;
        let total = meta.len();
        if total == 0 || start >= total {
            return Err("InvalidRange");
        }
        let end = end_inclusive.unwrap_or(total - 1).min(total - 1);
        if end < start {
            return Err("InvalidRange");
        }
        let len = (end - start + 1) as usize;
        let mut f = fs::File::open(&obj_path).await.map_err(|_| "NoSuchKey")?;
        f.seek(std::io::SeekFrom::Start(start))
            .await
            .map_err(|_| "InternalError")?;
        let mut buf = vec![0u8; len];
        f.read_exact(&mut buf).await.map_err(|_| "InternalError")?;
        Ok((buf, start, end, total))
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
            self.archive_existing_version(bucket, key, &obj_path).await;
            fs::remove_file(obj_path)
                .await
                .map_err(|_| "InternalError")?;
        }
        Ok(())
    }

    pub async fn restore_latest_version(
        &self,
        bucket: &str,
        key: &str,
    ) -> Result<String, &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        let obj_path = self.safe_object_path(bucket, key)?;
        let ver_dir = b_path.join("_versions").join(key);
        let mut rd = fs::read_dir(&ver_dir).await.map_err(|_| "NoSuchVersion")?;
        let mut versions = Vec::new();
        while let Ok(Some(e)) = rd.next_entry().await {
            versions.push(e.path());
        }
        versions.sort();
        let latest = versions.pop().ok_or("NoSuchVersion")?;
        if let Some(parent) = obj_path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|_| "InternalError")?;
        }
        fs::copy(&latest, &obj_path)
            .await
            .map_err(|_| "InternalError")?;
        let data = fs::read(&obj_path).await.map_err(|_| "InternalError")?;
        let mut hasher = Md5::new();
        hasher.update(&data);
        Ok(hex::encode(hasher.finalize()))
    }

    pub async fn copy_object(
        &self,
        src_bucket: &str,
        src_key: &str,
        dst_bucket: &str,
        dst_key: &str,
    ) -> Result<(String, String), &'static str> {
        let (data, _) = self.get_object(src_bucket, src_key).await?;
        let etag = self.put_object(dst_bucket, dst_key, &data).await?;
        Ok((etag, Utc::now().to_rfc3339()))
    }

    pub async fn create_multipart_upload(
        &self,
        bucket: &str,
        key: &str,
    ) -> Result<String, &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        if !b_path.exists() {
            return Err("NoSuchBucket");
        }
        let _ = self.safe_object_path(bucket, key)?;
        let upload_id = Uuid::now_v7().simple().to_string();
        let up_dir = b_path.join("_multipart").join(&upload_id);
        fs::create_dir_all(&up_dir)
            .await
            .map_err(|_| "InternalError")?;
        Ok(upload_id)
    }

    pub async fn upload_part(
        &self,
        bucket: &str,
        key: &str,
        upload_id: &str,
        part_number: u32,
        bytes: &[u8],
    ) -> Result<String, &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        let _ = self.safe_object_path(bucket, key)?;
        if part_number == 0
            || upload_id.contains('.')
            || upload_id.contains('/')
            || upload_id.contains('\\')
        {
            return Err("InvalidPart");
        }
        let up_dir = b_path.join("_multipart").join(upload_id);
        if !up_dir.exists() {
            return Err("NoSuchUpload");
        }
        let part_path = up_dir.join(format!("part_{:06}.bin", part_number));
        fs::write(&part_path, bytes)
            .await
            .map_err(|_| "InternalError")?;
        let mut hasher = Md5::new();
        hasher.update(bytes);
        Ok(hex::encode(hasher.finalize()))
    }

    pub async fn complete_multipart_upload(
        &self,
        bucket: &str,
        key: &str,
        upload_id: &str,
    ) -> Result<String, &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        let obj_path = self.safe_object_path(bucket, key)?;
        if upload_id.contains('.') || upload_id.contains('/') || upload_id.contains('\\') {
            return Err("NoSuchUpload");
        }
        let up_dir = b_path.join("_multipart").join(upload_id);
        if !up_dir.exists() {
            return Err("NoSuchUpload");
        }
        let mut rd = fs::read_dir(&up_dir).await.map_err(|_| "InternalError")?;
        let mut parts = Vec::new();
        while let Ok(Some(e)) = rd.next_entry().await {
            parts.push(e.path());
        }
        parts.sort();
        if parts.is_empty() {
            return Err("InvalidPart");
        }
        if let Some(parent) = obj_path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|_| "InternalError")?;
        }
        self.archive_existing_version(bucket, key, &obj_path).await;

        let tmp_path = obj_path.with_extension(format!("tmp_{}", Uuid::now_v7().simple()));
        let mut out = fs::File::create(&tmp_path)
            .await
            .map_err(|_| "InternalError")?;
        let mut hasher = Md5::new();
        for p in parts {
            let chunk = fs::read(&p).await.map_err(|_| "InternalError")?;
            hasher.update(&chunk);
            out.write_all(&chunk).await.map_err(|_| "InternalError")?;
        }
        let _ = out.sync_all().await;
        drop(out);
        fs::rename(&tmp_path, &obj_path)
            .await
            .map_err(|_| "InternalError")?;
        let _ = fs::remove_dir_all(&up_dir).await;
        Ok(hex::encode(hasher.finalize()))
    }

    pub async fn abort_multipart_upload(
        &self,
        bucket: &str,
        upload_id: &str,
    ) -> Result<(), &'static str> {
        let b_path = self.safe_bucket_path(bucket)?;
        if upload_id.contains('.') || upload_id.contains('/') || upload_id.contains('\\') {
            return Err("NoSuchUpload");
        }
        let up_dir = b_path.join("_multipart").join(upload_id);
        if up_dir.exists() {
            fs::remove_dir_all(&up_dir)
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
            if let Some(name) = entry.file_name().to_str()
                && (name == "_multipart" || name == "_versions")
            {
                continue;
            }
            Box::pin(collect_recursive(root, &path, prefix, out)).await;
        } else if let Ok(rel) = path.strip_prefix(root) {
            let key = rel.to_string_lossy().replace('\\', "/");
            if key.contains(".tmp_") || !key.starts_with(prefix) {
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
