use super::*;
use std::io::Write;

#[cfg(unix)]
#[test]
fn extracted_files_keep_exec_bit_drop_setuid_and_stay_owner_writable() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let zip_path = tmp.path().join("perm.zip");
    let file = std::fs::File::create(&zip_path).unwrap();
    let mut zw = zip::ZipWriter::new(file);
    for (name, mode) in [("run.sh", 0o755u32), ("suid.sh", 0o4755), ("ro.txt", 0o444)] {
        let opts = zip::write::SimpleFileOptions::default().unix_permissions(mode);
        zw.start_file(name, opts).unwrap();
        zw.write_all(b"x").unwrap();
    }
    zw.finish().unwrap();
    let (_guard, dest) = extract_zip(&zip_path).unwrap();
    let mode = |name: &str| std::fs::metadata(dest.join(name)).unwrap().permissions().mode() & 0o7777;
    assert_eq!(mode("run.sh"), 0o755);
    assert_eq!(mode("suid.sh"), 0o755, "setuid must be dropped");
    assert_eq!(mode("ro.txt"), 0o644, "owner must be able to read and write");
}
