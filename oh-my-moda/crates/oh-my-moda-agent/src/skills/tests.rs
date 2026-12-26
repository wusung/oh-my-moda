use super::*;
use std::io::Write;

fn write_skill(dir: &Path, name: &str, frontmatter: &str, body: &str) -> PathBuf {
    let skill_dir = dir.join(name);
    std::fs::create_dir_all(&skill_dir).unwrap();
    let content = format!("---\n{frontmatter}\n---\n{body}");
    std::fs::write(skill_dir.join("SKILL.md"), content).unwrap();
    skill_dir
}

#[test]
fn parses_valid_skill_md() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = write_skill(tmp.path(), "hello", "name: hello\ndescription: greets", "Say hi");
    let skill = load_skill_from_dir(&dir).unwrap();
    assert_eq!(skill.name, "hello");
    assert_eq!(skill.description, "greets");
    assert!(!skill.is_executable());
    assert_eq!(skill.body, "Say hi");
}

#[test]
fn rejects_skill_name_with_path_traversal() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("evil");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), "---\nname: ../escape\n---\nbody").unwrap();
    assert!(load_skill_from_dir(&dir).is_err());
}

#[test]
fn rejects_missing_frontmatter() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("bad");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), "no frontmatter here").unwrap();
    assert!(load_skill_from_dir(&dir).is_err());
}

#[test]
fn find_skill_searches_paths_in_order() {
    let tmp = tempfile::tempdir().unwrap();
    let p1 = tmp.path().join("a");
    let p2 = tmp.path().join("b");
    std::fs::create_dir_all(&p1).unwrap();
    std::fs::create_dir_all(&p2).unwrap();
    write_skill(&p2, "greet", "name: greet\ndescription: from-b", "");
    let found = find_skill(&[p1.clone(), p2.clone()], "greet").unwrap();
    assert_eq!(found.description, "from-b");
    assert!(find_skill(&[p1, p2], "missing").is_err());
}

#[tokio::test]
async fn execute_script_skill_passes_args() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = write_skill(tmp.path(), "echoer", "name: echoer\ndescription: echoes", "");
    let script = dir.join("run.sh");
    std::fs::write(&script, "#!/bin/sh\necho \"args: $*\"\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let skill = load_skill_from_dir(&dir).unwrap();
    assert!(skill.is_executable());
    let out = execute_skill(&skill, &["a".to_string(), "b c".to_string()]).await.unwrap();
    assert!(out.contains("args: a b c"), "unexpected output: {out}");
}

/// D-225（AC-320-07）：沒有執行權限的腳本依第一行選擇 shell，沒有指定時用 bash。
#[cfg(target_os = "linux")]
#[tokio::test]
async fn scripts_without_permission_follow_their_first_line() {
    use std::os::unix::fs::PermissionsExt;
    let sh = std::process::Command::new("sh").args(["-c", "readlink /proc/$$/exe; :"]).output().unwrap();
    let sh = String::from_utf8(sh.stdout).unwrap();
    let bash = format!("{}\n", std::fs::canonicalize("/bin/bash").unwrap().display());
    let tmp = tempfile::tempdir().unwrap();
    let dir = write_skill(tmp.path(), "shell", "name: shell\ndescription: x", "");
    let script = dir.join("run.sh");
    for (first, body, expected) in [
        ("#!/bin/bash", "a=(1 2); echo ${#a[@]} $1", "2 arg\n"),
        ("", "a=(1 2); echo ${#a[@]} $1", "2 arg\n"),
        ("#!/bin/bash", "readlink /proc/$$/exe; :", bash.as_str()),
        ("#!/bin/sh", "readlink /proc/$$/exe; :", sh.as_str()),
    ] {
        std::fs::write(&script, format!("{first}\n{body}\n")).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o644)).unwrap();
        let skill = load_skill_from_dir(&dir).unwrap();
        assert_eq!(execute_skill(&skill, &["arg".to_string()]).await.unwrap(), expected, "{first} {body}");
    }
}

#[tokio::test]
async fn execute_failing_skill_reports_error_without_panicking() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = write_skill(tmp.path(), "boom", "name: boom\ndescription: fails", "");
    let script = dir.join("run.sh");
    std::fs::write(&script, "#!/bin/sh\necho some-error >&2\nexit 3\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let skill = load_skill_from_dir(&dir).unwrap();
    let err = execute_skill(&skill, &[]).await.unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("exit 3"), "unexpected error: {msg}");
    assert!(msg.contains("some-error"), "unexpected error: {msg}");
}

#[tokio::test]
async fn retry_on_etxtbsy_retries_then_succeeds() {
    let mut calls = 0;
    let res = retry_on_etxtbsy(|| {
        calls += 1;
        if calls < 3 {
            Err(std::io::Error::from_raw_os_error(ETXTBSY))
        } else {
            Ok(calls)
        }
    })
    .await;
    assert_eq!(res.unwrap(), 3);
    assert_eq!(calls, 3);
}

#[tokio::test]
async fn retry_on_etxtbsy_gives_up_after_max_attempts() {
    let mut calls = 0;
    let res: std::io::Result<()> = retry_on_etxtbsy(|| {
        calls += 1;
        Err(std::io::Error::from_raw_os_error(ETXTBSY))
    })
    .await;
    assert_eq!(res.unwrap_err().raw_os_error(), Some(ETXTBSY));
    assert_eq!(calls, ETXTBSY_MAX_ATTEMPTS);
}

#[tokio::test]
async fn retry_on_etxtbsy_does_not_retry_other_errors() {
    let mut calls = 0;
    let res: std::io::Result<()> = retry_on_etxtbsy(|| {
        calls += 1;
        Err(std::io::Error::from(std::io::ErrorKind::NotFound))
    })
    .await;
    assert_eq!(res.unwrap_err().kind(), std::io::ErrorKind::NotFound);
    assert_eq!(calls, 1);
}

#[tokio::test]
async fn execute_skill_timeout() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = write_skill(
        tmp.path(),
        "slow",
        "name: slow\ndescription: slow\ntimeout_secs: 1",
        "",
    );
    let script = dir.join("run.sh");
    std::fs::write(&script, "#!/bin/sh\nsleep 10\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let skill = load_skill_from_dir(&dir).unwrap();
    let err = execute_skill(&skill, &[]).await.unwrap_err();
    assert!(format!("{err}").contains("timed out"));
}

#[test]
fn list_installed_skills_finds_valid_and_warns_on_invalid() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "good", "name: good\ndescription: ok", "");
    std::fs::create_dir_all(tmp.path().join("broken")).unwrap(); // no SKILL.md -> skipped silently
    let bad = tmp.path().join("bad");
    std::fs::create_dir_all(&bad).unwrap();
    std::fs::write(bad.join("SKILL.md"), "---\nname: bad name with spaces!\n---\n").unwrap();
    let (skills, warnings) = list_installed_skills(&[tmp.path().to_path_buf()]);
    assert_eq!(skills.len(), 1);
    assert_eq!(skills[0].name, "good");
    assert_eq!(warnings.len(), 1);
}
