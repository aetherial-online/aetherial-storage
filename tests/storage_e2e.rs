use std::fs;
use std::process::Command;
use uuid::Uuid;

#[test]
fn test_e2e_cli_multipart_versioning_and_asimg_cloning() {
    let exe = env!("CARGO_BIN_EXE_aetherial-storage");
    let tmp_root =
        std::env::temp_dir().join(format!("aetherial_s3_test_{}", Uuid::now_v7().simple()));
    let data_dir = tmp_root.join("data");
    fs::create_dir_all(&data_dir).unwrap();

    let run = |args: &[&str]| {
        let out = Command::new(exe)
            .args(args)
            .env("AETHERIAL_S3_DATA_DIR", &data_dir)
            .output()
            .expect("failed to execute binary");
        assert!(
            out.status.success(),
            "Command {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    // 1. Create bucket & upload object
    let src_file = tmp_root.join("sample.bin");
    fs::write(&src_file, b"v1-payload-aetherial-storage").unwrap();
    run(&["mb", "prod-bucket"]);
    run(&[
        "put",
        src_file.to_str().unwrap(),
        "prod-bucket/dir/sample.bin",
    ]);

    // 2. Overwrite object (v2) -> archives v1
    fs::write(&src_file, b"v2-updated-payload").unwrap();
    run(&[
        "put",
        src_file.to_str().unwrap(),
        "prod-bucket/dir/sample.bin",
    ]);

    // 3. Export bucket to portable .asimg & clone into new bucket
    let img_file = tmp_root.join("backup.asimg");
    run(&[
        "snapshot",
        "create",
        "prod-bucket",
        img_file.to_str().unwrap(),
    ]);
    run(&[
        "snapshot",
        "restore",
        img_file.to_str().unwrap(),
        "cloned-bucket",
    ]);

    let cloned_out = tmp_root.join("cloned_sample.bin");
    run(&[
        "get",
        "cloned-bucket/dir/sample.bin",
        cloned_out.to_str().unwrap(),
    ]);
    assert_eq!(fs::read(&cloned_out).unwrap(), b"v2-updated-payload");

    // 4. Delete & restore previous version
    run(&["rm", "prod-bucket/dir/sample.bin"]);
    run(&["restore", "prod-bucket/dir/sample.bin"]);
    let restored_out = tmp_root.join("restored_v2.bin");
    run(&[
        "get",
        "prod-bucket/dir/sample.bin",
        restored_out.to_str().unwrap(),
    ]);
    assert_eq!(fs::read(&restored_out).unwrap(), b"v2-updated-payload");

    // 5. Verify integrity across all buckets
    let verify_out = run(&["verify"]);
    assert!(verify_out.contains("Integrity: OK"));

    let _ = fs::remove_dir_all(&tmp_root);
}
