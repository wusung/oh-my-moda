//! FR-073-18 的候選與接受規則（AC-073-28～30）。`plan` 的路徑為假路徑，存在與否由 `present` 指定。

use super::*;
use oh_my_moda_config::permission::deny_read_hit_allowing;
use oh_my_moda_config::settings::sandbox::{CredentialsPreset, SandboxFilesystem, SandboxTrusted};

const HOME: &str = "/home/tester";
const AWS: &str = "/home/tester/.aws";
const SSH: &str = "/home/tester/.ssh";

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn pb(items: &[&str]) -> Vec<PathBuf> {
    items.iter().map(PathBuf::from).collect()
}

fn reopen(location: &str, path: &str) -> Reopen {
    Reopen { location: PathBuf::from(location), path: PathBuf::from(path) }
}

fn identity(p: &Path) -> PathBuf {
    p.to_path_buf()
}

/// 只有 `AWS` 為憑證位置的候選。
fn aws_only() -> Credentials {
    Credentials { locations: pb(&[AWS]), ..Default::default() }
}

fn run(cred: &Credentials, user: &[&str], hidden: &[&str], present: &[&str], map: &dyn Fn(&Path) -> PathBuf) -> Plan {
    let mut resolve = |p: &Path| anyhow::Ok(map(p));
    let exists = |p: &Path| present.iter().any(|x| Path::new(x) == p);
    plan(cred, &mut resolve, &exists, &pb(user), &pb(hidden)).unwrap()
}

// ---- 候選（Credentials::new）----

/// `settings` 的 `denyRead` 與一般 allowRead 為專案層（不信任），`trusted` 為使用者層。
fn settings(project_allow: &[&str], trusted_allow: &[&str]) -> SandboxSettings {
    let mut allow_read = list(project_allow);
    allow_read.extend(list(trusted_allow));
    SandboxSettings {
        enabled: false,
        filesystem: SandboxFilesystem { allow_read, ..Default::default() },
        trusted: SandboxTrusted { allow_read: list(trusted_allow), ..Default::default() },
        ..Default::default()
    }
}

#[test]
fn project_allow_read_is_general_and_untrusted() {
    let s = settings(&[&format!("{AWS}/credentials")], &[]);
    let c = Credentials::new(&s, Path::new("/work"), &[PathBuf::from(HOME)]);
    assert!(c.reopened.is_empty());
    assert_eq!(c.general, vec![General { trusted: false, path: PathBuf::from(format!("{AWS}/credentials")) }]);
}

#[test]
fn preset_none_yields_no_locations_or_reopens() {
    let mut s = settings(&[], &[AWS]);
    s.credentials.preset = Some(CredentialsPreset::Off);
    let c = Credentials::new(&s, Path::new("/work"), &[PathBuf::from(HOME)]);
    assert!(c.locations.is_empty() && c.reopened.is_empty() && c.writable.is_empty() && c.ssh_visible.is_empty());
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
    let got = Credentials::new(&SandboxSettings::default(), Path::new("/work"), &[home.path().to_path_buf()]).ssh_visible;
    assert_eq!(got, vec![ssh.join("known_hosts"), ssh.join("allowed_signers"), ssh.join("a.pub"), ssh.join("b.pub")]);
}

#[test]
fn trusted_reopen_is_recorded_only_inside_a_location() {
    let s = settings(&[], &[&format!("{AWS}/config"), HOME]);
    let c = Credentials::new(&s, Path::new("/work"), &[PathBuf::from(HOME)]);
    assert_eq!(c.reopened, vec![reopen(AWS, &format!("{AWS}/config"))]);
}

// ---- 接受規則（plan）----

#[test]
fn whole_location_reopen_drops_it_from_hidden() {
    let c = Credentials { reopened: vec![reopen(AWS, AWS)], ..aws_only() };
    let p = run(&c, &[], &[AWS], &[AWS], &identity);
    assert!(p.hidden.is_empty());
    assert!(p.visible.contains(&PathBuf::from(AWS)));
}

#[test]
fn missing_reopen_target_is_skipped() {
    let c = Credentials { reopened: vec![reopen(AWS, &format!("{AWS}/credentials"))], ..aws_only() };
    let p = run(&c, &[], &[AWS], &[AWS], &identity);
    assert!(p.visible.is_empty());
    assert_eq!(p.hidden, pb(&[AWS]));
}

#[test]
fn user_deny_equal_or_deeper_wins_over_trusted_reopen() {
    let c = Credentials { reopened: vec![reopen(AWS, &format!("{AWS}/config"))], ..aws_only() };
    let same = run(&c, &[&format!("{AWS}/config")], &[AWS], &[&format!("{AWS}/config")], &identity);
    assert!(same.visible.is_empty());
    let shallower = run(&c, &[AWS], &[AWS], &[&format!("{AWS}/config")], &identity);
    assert_eq!(shallower.visible, pb(&[&format!("{AWS}/config")]));
}

#[test]
fn reopen_that_resolves_into_another_location_is_rejected() {
    // `~/.aws` 是連結到 `~/.ssh`：`~/.aws/config` 解析後落在另一個憑證位置，不採用。
    let c = Credentials { locations: pb(&[AWS, SSH]), reopened: vec![reopen(AWS, &format!("{AWS}/config"))], ..Default::default() };
    let to_ssh = |p: &Path| -> PathBuf {
        match p.strip_prefix(AWS) {
            Ok(rel) => PathBuf::from(SSH).join(rel),
            Err(_) => p.to_path_buf(),
        }
    };
    let p = run(&c, &[], &[AWS, SSH], &[&format!("{SSH}/config")], &to_ssh);
    assert!(p.visible.is_empty());
}

#[test]
fn project_link_into_credentials_is_ignored_even_under_general_allow() {
    // 專案 allowRead `/work/link`，解析後為 `~/.aws/credentials`：不生效。
    let c = Credentials { general: vec![General { trusted: false, path: PathBuf::from("/work/link") }], ..aws_only() };
    let to_aws = |p: &Path| if p == Path::new("/work/link") { PathBuf::from(format!("{AWS}/credentials")) } else { p.to_path_buf() };
    let p = run(&c, &[AWS], &[AWS], &[&format!("{AWS}/credentials")], &to_aws);
    assert!(p.visible.is_empty());
}

#[test]
fn general_allow_reopens_only_strictly_deeper_than_user_deny() {
    let c = Credentials { general: vec![General { trusted: false, path: PathBuf::from("/w/a") }], ..Default::default() };
    assert_eq!(run(&c, &["/w"], &[], &["/w/a"], &identity).general, pb(&["/w/a"]));
    assert!(run(&c, &["/w/a"], &[], &["/w/a"], &identity).general.is_empty());
}

#[test]
fn ssh_public_file_is_visible_only_when_not_user_denied() {
    let c = Credentials { locations: pb(&[SSH]), ssh_visible: pb(&[&format!("{SSH}/known_hosts")]), ..Default::default() };
    let file = format!("{SSH}/known_hosts");
    assert_eq!(run(&c, &[], &[SSH], &[&file], &identity).visible, pb(&[&file]));
    assert!(run(&c, &[SSH], &[SSH], &[&file], &identity).visible.is_empty());
}

#[test]
fn trusted_write_inside_location_stays_writable_and_unhidden() {
    let c = Credentials { reopened: vec![reopen(AWS, AWS)], writable: vec![reopen(AWS, AWS)], ..aws_only() };
    let p = run(&c, &[], &[AWS], &[AWS], &identity);
    assert_eq!(p.writable, pb(&[AWS]));
    assert!(p.visible.is_empty());
    assert!(p.hidden.is_empty());
}

// ---- 文字檢查（effective_allow_read）----

fn text_hit(cmd: &str, s: &SandboxSettings) -> bool {
    let cwd = Path::new("/work/proj");
    let home = Some(Path::new(HOME));
    let allow = effective_allow_read(s, cwd, home);
    deny_read_hit_allowing(cmd, &s.filesystem.deny_read, &allow, cwd, home).is_some()
}

#[test]
fn project_allow_read_cannot_reopen_credential_location_in_text_check() {
    let mut s = settings(&[&format!("{AWS}/credentials")], &[]);
    s.filesystem.deny_read = list(&[AWS]);
    assert!(text_hit(&format!("cat {AWS}/credentials"), &s));
}

#[test]
fn trusted_allow_read_reopens_credential_location_in_text_check() {
    let mut s = settings(&[], &[&format!("{AWS}/credentials")]);
    s.filesystem.deny_read = list(&[AWS]);
    assert!(!text_hit(&format!("cat {AWS}/credentials"), &s));
    assert!(text_hit(&format!("cat {AWS}/config"), &s));
}

// ---- 一般 allowRead 與連結（lead 退回 1、2）----

#[test]
fn trusted_general_resolving_into_another_location_is_rejected() {
    // `~/.aws -> ~/.ssh`：信任的一般 allowRead `~/.aws/config` 解析到 `~/.ssh/config`，不採用，`~/.ssh` 仍隱藏。
    let c = Credentials { locations: pb(&[AWS, SSH]), general: vec![General { trusted: true, path: PathBuf::from(format!("{AWS}/config")) }], ..Default::default() };
    let to_ssh = |p: &Path| -> PathBuf {
        match p.strip_prefix(AWS) {
            Ok(rel) => PathBuf::from(SSH).join(rel),
            Err(_) => p.to_path_buf(),
        }
    };
    let p = run(&c, &[HOME_SLASH], &[AWS, SSH], &[&format!("{SSH}/config")], &to_ssh);
    assert!(p.general.is_empty() && p.visible.is_empty());
    assert!(p.hidden.contains(&PathBuf::from(SSH)));
}

#[test]
fn general_inside_a_location_is_never_adopted_even_if_trusted() {
    // 位置內的一般項目不採用；重新開放只走 reopened。
    let c = Credentials { locations: pb(&[AWS]), general: vec![General { trusted: true, path: PathBuf::from(format!("{AWS}/config")) }], ..Default::default() };
    let p = run(&c, &[AWS], &[AWS], &[&format!("{AWS}/config")], &identity);
    assert!(p.general.is_empty());
}

#[test]
fn general_ancestor_of_a_location_needs_trust() {
    // `/h` 是 `~/.aws` 的上層：非信任不採用；信任才採用。
    let untrusted = Credentials { locations: pb(&[AWS]), general: vec![General { trusted: false, path: PathBuf::from(HOME_SLASH) }], ..Default::default() };
    assert!(run(&untrusted, &["/"], &[AWS], &[HOME_SLASH], &identity).general.is_empty());
    let trusted = Credentials { locations: pb(&[AWS]), general: vec![General { trusted: true, path: PathBuf::from(HOME_SLASH) }], ..Default::default() };
    assert_eq!(run(&trusted, &["/"], &[AWS], &[HOME_SLASH], &identity).general, pb(&[HOME_SLASH]));
}

#[test]
fn whole_reopen_of_a_location_that_links_elsewhere_keeps_target_hidden() {
    // `~/.aws -> ~/.ssh`，信任的 reopened 為 `~/.aws` 本身：解析後落在另一個憑證位置，不採用，`~/.ssh` 仍隱藏。
    let c = Credentials { locations: pb(&[AWS, SSH]), reopened: vec![reopen(AWS, AWS)], ..Default::default() };
    let to_ssh = |p: &Path| -> PathBuf {
        match p.strip_prefix(AWS) {
            Ok(rel) => PathBuf::from(SSH).join(rel),
            Err(_) => p.to_path_buf(),
        }
    };
    let p = run(&c, &[], &[AWS, SSH], &[SSH], &to_ssh);
    assert!(p.hidden.contains(&PathBuf::from(SSH)));
    assert!(p.visible.is_empty());
}

// ---- 啟動提示與寫入附註（裁決 10、11）----

#[test]
fn startup_hint_lists_only_existing_hidden_services() {
    let c = Credentials {
        locations: pb(&[AWS, SSH]),
        services: vec![("AWS", PathBuf::from(AWS)), ("SSH", PathBuf::from(SSH))],
        ..Default::default()
    };
    let text = c.startup_hint(&|p| p == Path::new(AWS)).unwrap();
    assert!(text.contains("your AWS credentials"), "{text}");
    assert!(!text.contains("SSH"), "{text}");
    assert!(text.contains("sandbox.filesystem.allowRead") && text.contains("sandbox.credentials.preset to \"none\""));
    assert!(c.startup_hint(&|_| false).is_none());
}

#[test]
fn startup_hint_skips_locations_reopened_as_a_whole() {
    let c = Credentials {
        locations: pb(&[AWS]),
        services: vec![("AWS", PathBuf::from(AWS))],
        reopened: vec![reopen(AWS, AWS)],
        ..Default::default()
    };
    assert!(c.startup_hint(&|_| true).is_none());
}

#[test]
fn startup_hint_is_none_when_preset_is_none() {
    let mut s = settings(&[], &[]);
    s.credentials.preset = Some(CredentialsPreset::Off);
    let c = Credentials::new(&s, Path::new("/work"), &[PathBuf::from(HOME_SLASH)]);
    assert!(c.startup_hint(&|_| true).is_none());
}

#[test]
fn failure_note_only_when_output_names_a_hidden_location() {
    let hidden = pb(&[AWS]);
    assert!(failure_note(&format!("cat: {AWS}/x: No such file"), &hidden).is_some());
    assert!(failure_note("cat: nothing: No such file", &hidden).is_none());
    // 只提到 `.aws-sam`：不是 `~/.aws`，沒有附註。
    assert!(failure_note(&format!("cat: {AWS}-sam/x: No such file"), &hidden).is_none());
    // 先出現 `.aws-sam`，之後才出現 `.aws/x`：每一處都檢查，有附註。
    assert!(failure_note(&format!("{AWS}-sam/x\ncat: {AWS}/x: No such file"), &hidden).is_some());
}

const HOME_SLASH: &str = "/home/tester";

// ---- D-433／D-437 placeholders() ----

fn cred_with_locations(locs: &[&str]) -> Credentials {
    Credentials { locations: locs.iter().map(PathBuf::from).collect(), ..Default::default() }
}

#[test]
fn placeholders_lists_protected_categories_with_absent_kind() {
    // 每個服務的位置都應列出，並帶上正確的 Absent 種類（不存在時的佔位）。
    let c = cred_with_locations(&[AWS, &format!("{HOME}/.config/gcloud"), &format!("{HOME}/.vault-token"), ".terraformrc"]);
    let got: Vec<(&Path, Absent)> = c.placeholders().collect();
    assert!(got.iter().any(|(p, a)| p.to_str() == Some(AWS) && *a == Absent::PrivateDir), "{got:?}");
    assert!(got.iter().any(|(p, a)| p.to_str() == Some(&format!("{HOME}/.vault-token")) && *a == Absent::Json), "{got:?}");
    assert!(got.iter().any(|(p, a)| p.to_str() == Some(".terraformrc") && *a == Absent::Json), "{got:?}");
}

#[test]
fn placeholders_excludes_whole_location_writable() {
    // 信任來源將整個位置列為可寫時，不建立佔位（放行照舊）。
    let mut c = cred_with_locations(&[AWS]);
    c.writable = vec![Reopen { location: PathBuf::from(AWS), path: PathBuf::from(AWS) }];
    assert!(c.placeholders().next().is_none());
}

#[test]
fn placeholders_excludes_location_not_in_categories() {
    // 不屬於 CATEGORIES 的位置（Absent::Skip）不列入佔位。
    let c = cred_with_locations(&[AWS, "/home/tester/.nothing"]);
    let got: Vec<&Path> = c.placeholders().map(|(p, _)| p).collect();
    assert_eq!(got, vec![Path::new(AWS)]);
}

