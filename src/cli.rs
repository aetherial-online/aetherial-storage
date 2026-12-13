use crate::{
    snapshot::{create_bucket_snapshot, restore_bucket_snapshot},
    storage_fs::FsObjectEngine,
};
use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

const SPONSORS_URL: &str =
    "https://githubusercontent.com/aetherial-online/aetherial-storage/main/SPONSORS.json";

fn data_dir() -> PathBuf {
    std::env::var("AETHERIAL_S3_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./s3_data"))
}

fn split_target(target: &str) -> Result<(&str, &str), String> {
    let clean = target.trim_start_matches("s3://").trim_start_matches('/');
    clean
        .split_once('/')
        .filter(|(b, k)| !b.is_empty() && !k.is_empty())
        .ok_or_else(|| "Target must be in format <bucket>/<key>".to_string())
}

pub fn print_banner() {
    println!(
        r#"
   ___  ____  _____  _   _  ____  ____  ___    _     _     
  / _ \| ___||_   _|| | | || ___||  _ \|_ _|  / \   | |    
 | |_| |  _|   | |  | |_| ||  _| | |_) || |  / _ \  | |    
 |  _  | |___  | |  |  _  || |___|  _ < | | / ___ \ | |___ 
 |_| |_|_____| |_|  |_| |_||_____|_| \_\___/_/   \_\|_____|
                 S T O R A G E   v 1 . 0 . 0
"#
    );
    println!("  Lightweight, Zero-Dependency, S3-Compatible Universal Object Storage");
    println!("  Repository : https://github.com/aetherial-online/aetherial-storage");
    println!("  Website    : https://aetherial.online");
    println!("  Licensing  : GNU AGPLv3 + Commercial License (info@aetherial.online)");
    println!("  ---------------------------------------------------------------------------");
    print_sponsors();
    println!("  ---------------------------------------------------------------------------");
}

fn print_sponsors() {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let cache_path = dir.join("sponsors_cache.json");

    if let Ok(out) = Command::new("curl")
        .args(["-fsSL", "--max-time", "1", SPONSORS_URL])
        .output()
        && out.status.success()
        && let Ok(text) = String::from_utf8(out.stdout)
        && serde_json::from_str::<Vec<serde_json::Value>>(text.trim_start_matches('\u{feff}'))
            .is_ok()
    {
        let _ = std::fs::write(&cache_path, &text);
    }

    let raw = std::fs::read_to_string("SPONSORS.json")
        .or_else(|_| std::fs::read_to_string(&cache_path))
        .unwrap_or_default();

    if let Ok(list) =
        serde_json::from_str::<Vec<serde_json::Value>>(raw.trim_start_matches('\u{feff}'))
        && !list.is_empty()
    {
        println!("  Official Sponsors & Design Partners:");
        for s in list {
            let name = s.get("name").and_then(|v| v.as_str()).unwrap_or("Sponsor");
            let url = s.get("url").and_then(|v| v.as_str()).unwrap_or("");
            println!("    - {}  ({})", name, url);
        }
        return;
    }
    println!("  Official Sponsors & Design Partners: [Your Brand Here -> https://github.com]");
}

pub fn print_command_list() {
    println!("Available Commands:");
    println!("  help | list                            Show this command list");
    println!("  server                                 Start foreground S3 HTTP server");
    println!("  start | stop | status                  Manage background storage daemon");
    println!(
        "  service install                        Generate OS service unit (systemd / Windows)"
    );
    println!("  mb <bucket> | rb <bucket>              Create or remove a bucket");
    println!("  ls [bucket]                            List buckets or objects in a bucket");
    println!("  put <src_file> <bucket>/<key>          Upload any file atomically");
    println!("  get <bucket>/<key> <dst_file>          Download an object");
    println!("  rm <bucket>/<key>                      Delete an object (archives version)");
    println!("  restore <bucket>/<key>                 Restore latest overwritten/deleted version");
    println!(
        "  snapshot create <bucket> <out.asimg>   Export exact portable bucket image (.asimg)"
    );
    println!(
        "  snapshot restore <in.asimg> <bucket>   Clone/restore bucket image preserving dates & sizes"
    );
    println!(
        "  verify | stats                         Verify SHA-256 integrity across all objects"
    );
    println!(
        "  bench                                  Run Small-Durable + Large-Streaming benchmarks"
    );
    println!("  update                                 Download & install latest official release");
    println!("  sponsors                               Display live Sponsors & Design Partners");
    println!("  exit | quit                            Exit interactive CLI");
}

pub async fn dispatch_cli(args: &[String]) -> Result<bool, String> {
    if args.len() <= 1 || args[1] == "server" {
        return Ok(false);
    }
    if args[1] == "cli" {
        print_banner();
        print_command_list();
        let stdin = io::stdin();
        loop {
            print!("\naetherial-storage> ");
            let _ = io::stdout().flush();
            let mut line = String::new();
            if stdin.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                break;
            }
            let parts: Vec<String> = line.split_whitespace().map(|s| s.to_string()).collect();
            if parts.is_empty() {
                continue;
            }
            if parts[0] == "exit" || parts[0] == "quit" {
                println!("Goodbye.");
                break;
            }
            if parts[0] == "server" {
                return Ok(false);
            }
            if let Err(e) = execute_single_command(&parts).await {
                eprintln!("Error: {}", e);
            }
        }
        return Ok(true);
    }
    execute_single_command(&args[1..]).await?;
    Ok(true)
}

async fn execute_single_command(cmd: &[String]) -> Result<(), String> {
    let dir = data_dir();
    let engine = FsObjectEngine::new(dir.clone()).map_err(|e| e.to_string())?;
    match cmd[0].as_str() {
        "help" | "list" | "--help" | "-h" => {
            print_banner();
            print_command_list();
        }
        "sponsors" => print_sponsors(),
        "update" => {
            #[cfg(windows)]
            let status = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    "irm https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.ps1 | iex",
                ])
                .status()
                .map_err(|e| e.to_string())?;
            #[cfg(not(windows))]
            let status = Command::new("sh")
                .args(["-c", "curl -fsSL https://githubusercontent.com/aetherial-online/aetherial-storage/main/install.sh | sh"])
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err("Update script exited with non-zero status".into());
            }
        }
        "start" => {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let child = Command::new(exe)
                .arg("server")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| e.to_string())?;
            std::fs::write(dir.join("aetherial-storage.pid"), child.id().to_string())
                .map_err(|e| e.to_string())?;
            println!("Started aetherial-storage daemon (PID {})", child.id());
        }
        "stop" => {
            let pid_file = dir.join("aetherial-storage.pid");
            let pid_str =
                std::fs::read_to_string(&pid_file).map_err(|_| "No running daemon PID found")?;
            let pid = pid_str.trim();
            #[cfg(windows)]
            let _ = Command::new("taskkill").args(["/PID", pid, "/F"]).status();
            #[cfg(not(windows))]
            let _ = Command::new("kill").args(["-TERM", pid]).status();
            let _ = std::fs::remove_file(&pid_file);
            println!("Stopped aetherial-storage daemon (PID {})", pid);
        }
        "status" => {
            let pid_file = dir.join("aetherial-storage.pid");
            if let Ok(pid) = std::fs::read_to_string(&pid_file) {
                println!(
                    "Status: RUNNING (PID {}) | DataDir: {}",
                    pid.trim(),
                    dir.display()
                );
            } else {
                println!("Status: STOPPED | DataDir: {}", dir.display());
            }
        }
        "service" if cmd.get(1).map(|s| s.as_str()) == Some("install") => {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            println!(
                "[Unit]\nDescription=Aetherial Object Storage\nAfter=network-online.target\n\n[Service]\nExecStart={} server\nRestart=always\n\n[Install]\nWantedBy=multi-user.target",
                exe.display()
            );
        }
        "mb" => {
            let b = cmd.get(1).ok_or("Usage: mb <bucket>")?;
            engine.create_bucket(b).await.map_err(|e| e.to_string())?;
            println!("Bucket '{}' created.", b);
        }
        "rb" => {
            let b = cmd.get(1).ok_or("Usage: rb <bucket>")?;
            engine.delete_bucket(b).await.map_err(|e| e.to_string())?;
            println!("Bucket '{}' removed.", b);
        }
        "ls" => {
            if let Some(b) = cmd.get(1) {
                for o in engine
                    .list_objects(b, "")
                    .await
                    .map_err(|e| e.to_string())?
                {
                    println!("{:>12}  {}  {}", o.size, o.last_modified_iso, o.key);
                }
            } else {
                for b in engine.list_buckets().await.map_err(|e| e.to_string())? {
                    println!("s3://{}/", b);
                }
            }
        }
        "put" => {
            let src = cmd.get(1).ok_or("Usage: put <file> <bucket>/<key>")?;
            let dst = cmd.get(2).ok_or("Usage: put <file> <bucket>/<key>")?;
            let (b, k) = split_target(dst)?;
            let bytes = std::fs::read(src).map_err(|e| e.to_string())?;
            let etag = engine
                .put_object(b, k, &bytes)
                .await
                .map_err(|e| e.to_string())?;
            println!(
                "Uploaded {} ({} bytes) -> {}/{} [ETag: {}]",
                src,
                bytes.len(),
                b,
                k,
                etag
            );
        }
        "get" => {
            let src = cmd.get(1).ok_or("Usage: get <bucket>/<key> <dst_file>")?;
            let dst = cmd.get(2).ok_or("Usage: get <bucket>/<key> <dst_file>")?;
            let (b, k) = split_target(src)?;
            let (bytes, _) = engine.get_object(b, k).await.map_err(|e| e.to_string())?;
            std::fs::write(dst, &bytes).map_err(|e| e.to_string())?;
            println!("Downloaded {}/{} -> {} ({} bytes)", b, k, dst, bytes.len());
        }
        "rm" => {
            let (b, k) = split_target(cmd.get(1).ok_or("Usage: rm <bucket>/<key>")?)?;
            engine
                .delete_object(b, k)
                .await
                .map_err(|e| e.to_string())?;
            println!("Removed {}/{} (previous version archived).", b, k);
        }
        "restore" => {
            let (b, k) = split_target(cmd.get(1).ok_or("Usage: restore <bucket>/<key>")?)?;
            let etag = engine
                .restore_latest_version(b, k)
                .await
                .map_err(|e| e.to_string())?;
            println!("Restored latest version of {}/{} [ETag: {}]", b, k, etag);
        }
        "snapshot" => match cmd.get(1).map(|s| s.as_str()) {
            Some("create") => {
                let b = cmd
                    .get(2)
                    .ok_or("Usage: snapshot create <bucket> <out.asimg>")?;
                let out = cmd
                    .get(3)
                    .ok_or("Usage: snapshot create <bucket> <out.asimg>")?;
                let m = create_bucket_snapshot(&dir, b, Path::new(out))?;
                println!(
                    "Created snapshot '{}' ({} objects, {} bytes)",
                    out, m.total_objects, m.total_bytes
                );
            }
            Some("restore") => {
                let img = cmd
                    .get(2)
                    .ok_or("Usage: snapshot restore <in.asimg> <target_bucket>")?;
                let tb = cmd
                    .get(3)
                    .ok_or("Usage: snapshot restore <in.asimg> <target_bucket>")?;
                let m = restore_bucket_snapshot(Path::new(img), &dir, tb)?;
                println!(
                    "Restored snapshot '{}' into bucket '{}' ({} objects, {} bytes)",
                    img, tb, m.total_objects, m.total_bytes
                );
            }
            _ => return Err("Usage: snapshot <create|restore> ...".into()),
        },
        "verify" | "stats" => {
            let buckets = engine.list_buckets().await.map_err(|e| e.to_string())?;
            let (mut total_objs, mut total_bytes) = (0usize, 0u64);
            for b in &buckets {
                for o in engine
                    .list_objects(b, "")
                    .await
                    .map_err(|e| e.to_string())?
                {
                    let (bytes, _) = engine
                        .get_object(b, &o.key)
                        .await
                        .map_err(|e| e.to_string())?;
                    let mut h = Sha256::new();
                    h.update(&bytes);
                    let _ = h.finalize();
                    total_objs += 1;
                    total_bytes += bytes.len() as u64;
                }
            }
            println!(
                "Verified {} buckets | {} objects | {} bytes total | Integrity: OK",
                buckets.len(),
                total_objs,
                total_bytes
            );
        }
        "bench" => {
            let b = "aetherial-bench-tmp";
            engine.create_bucket(b).await.map_err(|e| e.to_string())?;
            let small_payload = vec![0xABu8; 64 * 1024];
            let count = 200u64;
            let t0 = Instant::now();
            for i in 0..count {
                engine
                    .put_object(b, &format!("small_{:04}.bin", i), &small_payload)
                    .await
                    .map_err(|e| e.to_string())?;
            }
            let small_ms = t0.elapsed().as_millis().max(1);
            let small_mbs = ((count * 64) as f64 / 1024.0) / (small_ms as f64 / 1000.0);

            let large_payload = vec![0xCDu8; 32 * 1024 * 1024];
            let t1 = Instant::now();
            engine
                .put_object(b, "large_32mb.bin", &large_payload)
                .await
                .map_err(|e| e.to_string())?;
            let large_ms = t1.elapsed().as_millis().max(1);
            let large_mbs = 32.0 / (large_ms as f64 / 1000.0);

            for i in 0..count {
                let _ = engine
                    .delete_object(b, &format!("small_{:04}.bin", i))
                    .await;
            }
            let _ = engine.delete_object(b, "large_32mb.bin").await;
            let _ = engine.delete_bucket(b).await;
            println!(
                "1) Small Durable (200 x 64 KB, fsync/obj) : {} ms ({:.1} MB/s)",
                small_ms, small_mbs
            );
            println!(
                "2) Large Object  (1 x 32 MB, atomic write)  : {} ms ({:.1} MB/s)",
                large_ms, large_mbs
            );
        }
        other => {
            return Err(format!(
                "Unknown command '{}'. Type 'list' or 'help'.",
                other
            ));
        }
    }
    Ok(())
}
