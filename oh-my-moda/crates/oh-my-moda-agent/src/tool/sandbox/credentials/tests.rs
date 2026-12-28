//! FR-073-18 專案層限制與文字檢查（AC-073-29、AC-073-30）。沙箱停用時也要成立。

use super::*;
use oh_my_moda_config::permission::deny_read_hit_allowing;
use oh_my_moda_config::settings::sandbox::{SandboxFilesystem, SandboxTrusted};

const HOME: &str = "/home/tester";

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// `deny`、`project_allow` 為專案層（非信任）；`trusted_allow` 為使用者層（信任）。
fn settings(deny: &[&str], project_allow: &[&str], trusted_allow: &[&str]) -> SandboxSettings {
    let mut allow_read = list(project_allow);
    allow_read.extend(list(trusted_allow));
    SandboxSettings {
        enabled: false,
        filesystem: SandboxFilesystem { deny_read: list(deny), allow_read, ..Default::default() },
        trusted: SandboxTrusted { allow_read: list(trusted_allow), ..Default::default() },
        ..Default::default()
    }
}

fn text_hit(cmd: &str, s: &SandboxSettings) -> bool {
    let cwd = Path::new("/work/proj");
    let home = Some(Path::new(HOME));
    let allow = effective_allow_read(s, cwd, home);
    deny_read_hit_allowing(cmd, &s.filesystem.deny_read, &allow, cwd, home).is_some()
}

#[test]
fn project_allow_read_cannot_reopen_credential_location() {
    // 使用者 denyRead ~/.aws，專案 allowRead ~/.aws/credentials：文字檢查仍擋下。
    let s = settings(&["~/.aws"], &["~/.aws/credentials"], &[]);
    assert!(text_hit("cat ~/.aws/credentials", &s));
}

#[test]
fn project_allow_read_above_credential_location_is_ignored() {
    // 專案 allowRead 指到憑證位置的上層（~/）也不生效。
    let s = settings(&["~/.aws"], &["~/"], &[]);
    assert!(text_hit("cat ~/.aws/credentials", &s));
}

#[test]
fn trusted_allow_read_reopens_credential_location() {
    // 同一項目寫在使用者層（信任來源）時放行。
    let s = settings(&["~/.aws"], &[], &["~/.aws/credentials"]);
    assert!(!text_hit("cat ~/.aws/credentials", &s));
    assert!(text_hit("cat ~/.aws/config", &s));
}

#[test]
fn project_allow_read_outside_credentials_still_applies() {
    // 一般目錄的專案層 allowRead 照常放行（AC-073-30）。
    let s = settings(&["/work/proj"], &["/work/proj/a"], &[]);
    assert!(!text_hit("cat /work/proj/a", &s));
    assert!(text_hit("cat /work/proj/b", &s));
}

#[test]
fn effective_list_keeps_non_overlapping_project_items() {
    let s = settings(&["~/.aws"], &["/work/proj/a", "~/.aws/credentials"], &[]);
    let eff = effective_allow_read(&s, Path::new("/work/proj"), Some(Path::new(HOME)));
    assert_eq!(eff, list(&["/work/proj/a"]));
}

#[test]
fn preset_none_hides_and_reopens_nothing() {
    let home = tempfile::tempdir().unwrap();
    let mut s = SandboxSettings::default();
    s.credentials.preset = Some(oh_my_moda_config::settings::sandbox::CredentialsPreset::Off);
    s.trusted.allow_read = vec![home.path().join(".aws").to_string_lossy().into_owned()];
    assert_eq!(Credentials::new(&s, Path::new("/work"), &[home.path().to_path_buf()]), Credentials::default());
}

#[test]
fn ssh_exceptions_are_regular_files_only_and_capped_by_name() {
    let home = tempfile::tempdir().unwrap();
    let ssh = home.path().join(".ssh");
    std::fs::create_dir_all(&ssh).unwrap();
    for name in ["known_hosts", "allowed_signers", "id_x", "b.pub", "a.pub"] {
        std::fs::write(ssh.join(name), "fake").unwrap();
    }
    // 指向私鑰的 *.pub 連結不開放。
    std::os::unix::fs::symlink(ssh.join("id_x"), ssh.join("leak.pub")).unwrap();
    let got = Credentials::new(&SandboxSettings::default(), Path::new("/work"), &[home.path().to_path_buf()]).reopened;
    assert_eq!(got, vec![ssh.join("known_hosts"), ssh.join("allowed_signers"), ssh.join("a.pub"), ssh.join("b.pub")]);
}

#[test]
fn trusted_reopen_applies_only_inside_a_location() {
    let home = tempfile::tempdir().unwrap();
    let h = home.path();
    let mut s = SandboxSettings::default();
    s.trusted.allow_read = vec![h.join(".aws/config").to_string_lossy().into_owned(), h.to_string_lossy().into_owned()];
    let got = Credentials::new(&s, Path::new("/work"), &[h.to_path_buf()]);
    assert!(got.reopened.contains(&h.join(".aws/config")));
    assert!(!got.reopened.contains(&h.to_path_buf()));
}

#[test]
fn project_allow_read_never_reopens_a_location() {
    // 專案層項目不進入 Credentials（只有信任來源的清單會被讀取）。
    let home = tempfile::tempdir().unwrap();
    let h = home.path();
    let mut s = SandboxSettings::default();
    s.filesystem.allow_read = vec![h.join(".aws/config").to_string_lossy().into_owned()];
    let got = Credentials::new(&s, Path::new("/work"), &[h.to_path_buf()]);
    assert!(!got.reopened.contains(&h.join(".aws/config")));
}
