use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub bind_addr: SocketAddr,
    pub data_dir: PathBuf,
    pub access_key: String,
    pub secret_key: String,
}

impl StorageConfig {
    pub fn from_env() -> Self {
        let bind_addr: SocketAddr = env::var("AETHERIAL_S3_BIND")
            .unwrap_or_else(|_| "0.0.0.0:9000".into())
            .parse()
            .expect("Invalid AETHERIAL_S3_BIND address");
        let data_dir =
            PathBuf::from(env::var("AETHERIAL_S3_DATA_DIR").unwrap_or_else(|_| "./s3_data".into()));
        let access_key =
            env::var("AETHERIAL_S3_ACCESS_KEY").unwrap_or_else(|_| "aetherialadmin".into());
        let secret_key =
            env::var("AETHERIAL_S3_SECRET_KEY").unwrap_or_else(|_| "aetherialsecret".into());

        Self {
            bind_addr,
            data_dir,
            access_key,
            secret_key,
        }
    }
}
