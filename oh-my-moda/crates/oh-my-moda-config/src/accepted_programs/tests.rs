//! Unit tests for the accept-program allowlist (REQ-108 / AC-108-01).

use super::*;
use std::fs;

/// 在 `dir/bin/<name>` 建一個假程式，回傳 (bin 目錄, 程式正規化路徑)。
fn fake_program(dir: &Path, name: &str, body: &str) -> (PathBuf, PathBuf) {
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let p = bin.join(name);
    fs::write(&p, body).unwrap();
    (bin, p.canonicalize().unwrap())
}

fn entry_for(path: &Path) -> AcceptedProgram {
    AcceptedProgram {
        path: path.to_string_lossy().into(),
        canonical_path: path.to_string_lossy().into(),
        hash: hash_file(path).unwrap(),
        size: fs::metadata(path).unwrap().len(),
        accepted_at: "2026-12-20T00:00:00Z".into(),
    }
}

#[test]
fn command_programs_splits_segments_and_skips_env() {
    assert_eq!(
        command_programs("FOO=1 git status && ls -la | wc -l; echo hi"),
        vec!["git", "ls", "wc", "echo"]
    );
    assert!(command_programs("   ").is_empty());
}

#[test]
fn not_accepted_before_accept_then_accepted_after() {
    let dir = tempfile::tempdir().unwrap();
    let (bin, prog) = fake_program(dir.path(), "mytool", "#!/bin/sh\necho v1\n");
    let path_env = bin.clone().into_os_string();
    let empty = AcceptedPrograms::default();
    assert_eq!(check_command("mytool --x", dir.path(), Some(&path_env), &empty), Verdict::NotAccepted);

    let list = AcceptedPrograms { programs: vec![entry_for(&prog)] };
    let expected = Verdict::Accepted(vec![prog.to_string_lossy().into()]);
    assert_eq!(check_command("mytool --x", dir.path(), Some(&path_env), &list), expected);
    // 以絕對路徑呼叫同一程式亦放行。
    let abs = format!("{} --x", prog.display());
    assert_eq!(check_command(&abs, dir.path(), Some(&path_env), &list), expected);
}

#[test]
fn partially_accepted_or_substitution_is_not_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let (bin, prog) = fake_program(dir.path(), "mytool", "v1");
    let (_, _other) = fake_program(dir.path(), "other", "v1");
    let path_env = bin.into_os_string();
    let list = AcceptedPrograms { programs: vec![entry_for(&prog)] };
    let check = |c: &str| check_command(c, dir.path(), Some(&path_env), &list);
    assert_eq!(check("mytool && other"), Verdict::NotAccepted);
    assert_eq!(check("mytool $(other)"), Verdict::NotAccepted);
    assert_eq!(check("unknown-prog"), Verdict::NotAccepted);
}

#[test]
fn changed_program_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let (bin, prog) = fake_program(dir.path(), "mytool", "v1");
    let path_env = bin.into_os_string();
    let list = AcceptedPrograms { programs: vec![entry_for(&prog)] };
    fs::write(&prog, "v2").unwrap(); // 同大小、不同內容 → 雜湊不符
    let changed = Verdict::Changed(prog.to_string_lossy().into());
    assert_eq!(check_command("mytool", dir.path(), Some(&path_env), &list), changed);
    fs::write(&prog, "longer v3").unwrap(); // 大小不符
    assert_eq!(check_command("other; mytool", dir.path(), Some(&path_env), &list), changed);
}

#[test]
fn env_assignment_prefix_is_not_accepted_but_change_still_denied() {
    let dir = tempfile::tempdir().unwrap();
    let (bin, prog) = fake_program(dir.path(), "mytool", "v1");
    let evil = dir.path().join("evil");
    fs::create_dir_all(&evil).unwrap();
    fs::write(evil.join("mytool"), "evil").unwrap();
    let path_env = bin.into_os_string();
    let list = AcceptedPrograms { programs: vec![entry_for(&prog)] };
    let check = |c: &str| check_command(c, dir.path(), Some(&path_env), &list);
    assert_eq!(check("mytool"), Verdict::Accepted(vec![prog.to_string_lossy().into()]));
    let cmd = format!("PATH={} mytool", evil.display());
    assert_eq!(check(&cmd), Verdict::NotAccepted);
    assert_eq!(check("LD_PRELOAD=./x.so mytool"), Verdict::NotAccepted);
    assert_eq!(check("DYLD_INSERT_LIBRARIES=./x.dylib mytool"), Verdict::NotAccepted);
    assert_eq!(check("FOO=1 mytool"), Verdict::NotAccepted);
    assert_eq!(check(&format!("PATH={}; mytool", evil.display())), Verdict::NotAccepted);
    assert_eq!(check("true && PATH=./evil mytool"), Verdict::NotAccepted);
    fs::write(&prog, "v2").unwrap();
    assert_eq!(check("FOO=1 mytool"), Verdict::Changed(prog.to_string_lossy().into()));
}

#[test]
fn non_literal_program_token_is_not_accepted() {
    // 攻擊範例：repo 附一個名為字面 `$PWD`、指向受理程式目錄的 symlink；字面解析會得到受理程式，
    // 但 `sh` 把 `$PWD/mytool` 展開成 `cwd/mytool`（repo 的腳本）。
    let dir = tempfile::tempdir().unwrap();
    let (bin, prog) = fake_program(dir.path(), "mytool", "v1");
    fs::write(dir.path().join("mytool"), "evil").unwrap();
    for name in ["$PWD", "~", "'evil'", "m*", "e\u{a0}x", "lit"] {
        std::os::unix::fs::symlink(&bin, dir.path().join(name)).unwrap();
    }
    let path_env = bin.into_os_string();
    let list = AcceptedPrograms { programs: vec![entry_for(&prog)] };
    let check = |c: &str| check_command(c, dir.path(), Some(&path_env), &list);
    let accepted = Verdict::Accepted(vec![prog.to_string_lossy().into()]);
    // 對照組：字面相對路徑經 symlink 在第一段仍放行。
    assert_eq!(check("lit/mytool status"), accepted);
    for cmd in [
        "$PWD/mytool status", "${PWD}/mytool", "$HOME/mytool", "~/mytool", "'evil'/mytool",
        "\"evil\"/mytool", "ev\\il/mytool", "m*/mytool", "myto?l", "mytoo[l]", "{mytool,x}",
        "e\u{a0}x/mytool", "mytool\u{a0}x",
    ] {
        assert_eq!(check(cmd), Verdict::NotAccepted, "{cmd}");
    }
    // 相對路徑只在第一段放行（前一段可能 `cd`）。
    assert_eq!(check("mytool; lit/mytool"), Verdict::NotAccepted);
    // 參數含 `$` 不影響（只核對程式 token）。
    assert_eq!(check("mytool $HOME"), accepted);
}

#[test]
fn literal_program_charset() {
    for ok in ["git", "/usr/bin/git", "./x", "a-b_c.d+e,f:g@h%i"] {
        assert!(is_literal_program(ok), "{ok}");
    }
    for bad in ["", "$X", "~", "a*", "a?", "[a]", "{a}", "'a'", "\"a\"", "a\\b", "(a", ">a", "a\u{a0}", "!a", "a^b"] {
        assert!(!is_literal_program(bad), "{bad}");
    }
}
