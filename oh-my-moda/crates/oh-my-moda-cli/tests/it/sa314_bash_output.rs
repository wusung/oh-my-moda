//! SA-314（REQ-294）端到端驗收：Bash 輸出過長時存檔並給預覽。
//!
//! 以 127.0.0.1 stub 收到的請求判定模型實際看到的內容；HOME、工作目錄、sessions 與 TMPDIR 都是暫存目錄。
#![cfg(unix)]

use crate::sa314_support::{bash, call, id_of, saved_path, Env, Run, OTHER_SESSION};
use serde_json::{json, Value};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use crate::sa314_support;

/// 輸出 `n` 個 `a`。
fn repeat(n: usize) -> String {
    fill(n, 'a')
}

fn fill(n: usize, c: char) -> String {
    format!("head -c {n} /dev/zero | tr '\\0' {c}")
}

/// 每 10 字元一段，內容為該段的起始位置。
fn positions(chars: usize) -> String {
    format!("awk 'BEGIN{{for(i=0;i<{chars};i+=10)printf \"%07d--\\n\",i}}'")
}

fn one(env: &Env, command: &str) -> Run {
    env.print(&[], vec![bash(command)])
}

#[test]
fn ac01_long_output_is_saved_and_previewed() {
    let env = Env::new();
    let run = env.print(&["--output-format", "stream-json", "--verbose"], vec![bash(&repeat(200_000))]);
    let (text, is_error) = run.result(0);
    assert!(!is_error && text.chars().count() <= 3_000, "{text}");
    let out = run.exec(0);
    assert!(out.stdout.starts_with("Output too large (195.3KB). Full output saved to: /"), "{}", out.stdout);
    assert!(out.stdout.contains(&format!("\n\nPreview (first 2KB):\n{}\n...", "a".repeat(2_000))), "{}", out.stdout);
    assert_eq!((out.stderr.as_str(), &out.status), ("", &json!(0)));

    let path = saved_path(&out.stdout);
    assert_eq!(std::fs::read(&path).unwrap(), vec![b'a'; 200_000]);
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!((mode(&path), mode(path.parent().unwrap())), (0o600, 0o700));
    let session = id_of(&path);
    assert_eq!(path.parent().unwrap(), env.at("sessions").canonicalize().unwrap().join(&session).join("tool-results"));

    // FR-294-09：逐字稿與 stream-json 也是替換後的內容。
    let transcript = std::fs::read_to_string(env.at("sessions").join(format!("{session}.messages.jsonl"))).unwrap();
    for (what, log) in [("transcript", &transcript), ("stream-json", &run.stdout)] {
        assert!(log.contains("Full output saved to") && !log.contains(&"a".repeat(2_001)), "{what}");
    }
    env.assert_no_temp_files();
}

#[test]
fn ac02_output_within_limit_is_unchanged() {
    for n in [29_000, 30_000] {
        let env = Env::new();
        let run = one(&env, &repeat(n));
        let expected = json!({"stdout": "a".repeat(n), "stderr": "", "status": 0});
        assert_eq!(serde_json::from_str::<Value>(&run.result(0).0).unwrap(), expected);
        assert_eq!(env.saved_files(), Vec::<std::path::PathBuf>::new());
    }
}

/// K2：多 1 個字元就存檔；stdout 與 stderr 合計。
#[test]
fn limit_counts_both_streams() {
    let env = Env::new();
    let both = |err: usize| format!("{}; ({}) >&2", repeat(15_000), fill(err, 'b'));
    let run = env.print(&[], vec![bash(&repeat(30_001)), bash(&both(15_000)), bash(&both(15_001))]);
    saved_path(&run.exec(0).stdout);
    let half = run.exec(1);
    assert_eq!((half.stdout.len(), half.stderr.len()), (15_000, 15_000));
    let over = run.exec(2);
    assert_eq!(over.stderr, "");
    let saved = std::fs::read_to_string(saved_path(&over.stdout)).unwrap();
    assert_eq!(saved, format!("{}\n--- stderr ---\n{}", "a".repeat(15_000), "b".repeat(15_001)));
}

fn assert_excerpt(text: &str, contains: &[&str], lacks: &[&str], removed: &str) {
    assert!((10_000..10_200).contains(&text.chars().count()), "{} chars", text.chars().count());
    for s in contains {
        assert!(text.contains(s), "missing {s}");
    }
    for s in lacks.iter().chain(&["0199990--", "saved to"]) {
        assert!(!text.contains(s), "unexpected {s}");
    }
    assert!(text.contains(&format!("... [{removed} characters truncated] ...")), "{removed}");
}

#[test]
fn ac03_failed_output_keeps_both_ends_of_the_read_back_range() {
    let command = format!("{}; exit 3", positions(200_000));
    let env = Env::new();
    let run = one(&env, &command);
    assert!(run.result(0).1);
    assert_eq!(run.exec(0).status, json!(3));
    assert_excerpt(&run.exec(0).stdout, &["0000000--", "0025010--", "0029990--"], &["0010000--", "0030000--"], "20000");
    let run = env.var("BASH_MAX_OUTPUT_LENGTH", "150000").print(&[], vec![bash(&command)]);
    assert_excerpt(&run.exec(0).stdout, &["0000000--", "0145010--", "0149990--"], &["0029990--", "0150000--"], "140000");
}

#[test]
fn ac03_threshold() {
    let env = Env::new();
    let run = env.print(&[], vec![bash(&format!("{}; exit 3", repeat(11_000))), bash(&format!("{}; exit 3", repeat(11_001)))]);
    assert_eq!(run.exec(0).stdout, "a".repeat(11_000));
    assert_excerpt(&run.exec(1).stdout, &[], &[], "1001");
    assert!(env.saved_files().is_empty());
}

#[test]
fn ac04_exit_code_one_depends_on_the_last_command() {
    let env = Env::new();
    std::fs::write(env.at("work/a"), "").unwrap();
    std::fs::write(env.at("work/b"), format!("{}\n", "b".repeat(98)).repeat(198)).unwrap();
    std::fs::write(env.at("work/s.sh"), format!("{}; exit 1", repeat(20_000))).unwrap();
    let run = env.print(&[], vec![bash("diff a b"), bash("sh s.sh"), bash(&format!("sh -c \"{}; exit 1\"", repeat(20_000)))]);
    let diff = run.exec(0);
    assert_eq!(diff.status, json!(1));
    assert!(diff.stdout.len() > 19_900 && !diff.stdout.contains("truncated"), "{}", diff.stdout.len());
    for i in [1, 2] {
        assert_eq!(run.exec(i).status, json!(1));
        assert_excerpt(&run.exec(i).stdout, &[], &[], "10000");
    }
}

#[test]
fn ac05_setting_overrides_the_variable() {
    let env = Env::new().setting("bashOutputMaxChars", json!(100_000)).var("BASH_MAX_OUTPUT_LENGTH", "5000");
    assert_eq!(one(&env, &repeat(90_000)).exec(0).stdout.len(), 90_000);
    let env = Env::new().setting("bashOutputMaxChars", json!(1_000));
    let run = env.print(&[], vec![bash(&repeat(4_000)), bash(&repeat(4_001))]);
    assert_eq!(run.exec(0).stdout.len(), 4_000);
    saved_path(&run.exec(1).stdout);
    // 不是正整數：忽略並警告，仍採用預設。
    let env = Env::new().setting("bashOutputMaxChars", json!("many"));
    let run = one(&env, &repeat(30_000));
    assert_eq!(run.exec(0).stdout.len(), 30_000);
    assert!(run.stderr.contains("bashOutputMaxChars"), "{}", run.stderr);
}

#[test]
fn ac06_variable_lowers_but_never_raises_the_limit() {
    let env = Env::new().var("BASH_MAX_OUTPUT_LENGTH", "5000");
    saved_path(&one(&env, &repeat(20_000)).exec(0).stdout);
    let env = Env::new().var("BASH_MAX_OUTPUT_LENGTH", "150000");
    saved_path(&one(&env, &repeat(60_000)).exec(0).stdout);
}

/// 第 0 輪產生存檔，之後各輪依存檔路徑呼叫 `next`。
fn follow_up(env: &Env, next: Vec<fn(&Path) -> sa314_support::Call>) -> Run {
    env.print_with(&[], move |turn, results| match turn {
        0 => Some(bash(&positions(200_000))),
        n => next.get(n - 1).map(|f| f(&saved_path(&sa314_support::exec(&results[0].0).stdout))),
    })
}

fn read(path: &Path) -> sa314_support::Call {
    call("read", json!({"path": path, "offset": 2, "limit": 2}))
}

fn grep(path: &Path) -> sa314_support::Call {
    call("grep", json!({"path": path, "pattern": "0199990|SECRET"}))
}

fn other(path: &Path) -> std::path::PathBuf {
    path.parent().unwrap().join("../..").join(OTHER_SESSION).join("tool-results/x.txt")
}

fn link(path: &Path) -> std::path::PathBuf {
    let link = path.with_file_name("link");
    if !link.exists() {
        symlink(path.ancestors().nth(4).unwrap().join("secret.txt"), &link).unwrap();
    }
    link
}

#[test]
fn ac09_own_results_need_no_approval() {
    let env = Env::new();
    let run = follow_up(&env, vec![read, grep, |p| call("glob", json!({"pattern": p}))]);
    let (text, is_error) = run.result(1);
    assert!(!is_error && text.contains("0000010--") && text.contains("0000020--"), "{text}");
    let (text, is_error) = run.result(2);
    assert!(!is_error && text.contains("0199990--"), "{text}");
    assert!(run.result(3).1, "只豁免 read 與 grep");
}

#[test]
fn ac13_other_sessions_and_links_still_need_approval() {
    let env = Env::new();
    env.other_session();
    let run = follow_up(&env, vec![|p| read(&other(p)), |p| grep(&other(p)), |p| read(&link(p)), |p| grep(&link(p)), |p| grep(p.parent().unwrap())]);
    for i in 1..=5 {
        let (text, is_error) = run.result(i);
        assert!(is_error && !text.contains("SECRET"), "call {i}: {text}");
    }
}

/// 豁免不得蓋過 deny 與 ask；寫入、編輯與 Bash 不豁免。
#[test]
fn rules_win_and_writes_are_not_exempt() {
    for kind in ["deny", "ask"] {
        let env = Env::new();
        let rule = format!("Read(/{}/**)", env.at("sessions").canonicalize().unwrap().display());
        let run = follow_up(&env.permission(kind, &rule), vec![read, grep]);
        for i in [1, 2] {
            assert!(run.result(i).1, "{kind} call {i}: {}", run.result(i).0);
        }
    }
    let env = Env::new();
    let run = follow_up(&env, vec![|p| call("write", json!({"path": p, "content": "x"})), |p| call("edit", json!({"path": p, "old_string": "0000010--", "new_string": "x"}))]);
    assert!(run.result(1).1 && run.result(2).1);
    assert_eq!(std::fs::metadata(&env.saved_files()[0]).unwrap().len(), 200_000);
}

/// blockReads 圍欄不擋自己的存檔，仍擋其他工作階段。
#[test]
fn own_results_are_inside_the_read_fence() {
    let env = Env::new().block_reads();
    env.other_session();
    let run = follow_up(&env, vec![read, grep, |p| read(&other(p)), |p| grep(&link(p))]);
    assert!(!run.result(1).1 && !run.result(2).1, "{} {}", run.result(1).0, run.result(2).0);
    assert!(run.result(3).1 && run.result(4).1);
}

#[test]
fn ac10_unwritable_directory_gives_an_excerpt() {
    let env = Env::new();
    let id = "3b0f7a52-6f0e-4a8e-9b57-0d3c1c5a0001";
    let dir = env.at("sessions").join(id).join("tool-results");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o500)).unwrap();
    let run = env.print(&["--session-id", id], vec![bash(&positions(200_000)), bash("echo next")]);
    let out = run.exec(0);
    assert!(!run.result(0).1 && out.status == json!(0));
    assert!(out.stdout.contains("could not be saved") && out.stdout.contains("0000000--") && out.stdout.contains("0199990--"), "{}", out.stdout);
    assert!(out.stdout.contains("[190000 characters truncated]") && out.stdout.chars().count() < 10_400);
    assert_eq!(run.exec(1).stdout, "next\n");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    env.assert_no_temp_files();
}

#[test]
fn ac11_multibyte_output_is_never_cut_inside_a_character() {
    let command = "awk 'BEGIN{for(i=0;i<200000;i++)printf \"中\"}'";
    let env = Env::new();
    let run = env.print(&[], vec![bash(command), bash(&format!("{command}; exit 3"))]);
    let (saved, failed) = (run.exec(0).stdout, run.exec(1).stdout);
    assert_eq!(saved.matches('中').count(), 2_000);
    assert_eq!(failed.matches('中').count(), 10_000);
    assert!(!saved.contains('\u{FFFD}') && !failed.contains('\u{FFFD}'));
    assert_eq!(std::fs::read_to_string(saved_path(&saved)).unwrap(), "中".repeat(200_000));
}

/// K5：Ctrl+C 後沒有殘留的子行程、工作檔與存檔。
#[test]
fn interrupt_leaves_nothing_behind() {
    let env = Env::new();
    let mut child = env.spawn(&["-p", "go"], |turn, _| (turn == 0).then(|| bash("echo $$ > pid; exec yes aaaaaaaa")));
    let pid: i32 = sa314_support::wait_for("pid 檔", || std::fs::read_to_string(env.at("work/pid")).ok()?.trim().parse().ok());
    std::thread::sleep(std::time::Duration::from_millis(500));
    child.signal(libc::SIGINT);
    child.wait();
    sa314_support::wait_for("子行程結束", || (unsafe { libc::kill(pid, 0) } != 0).then_some(()));
    assert!(env.saved_files().is_empty());
    env.assert_no_temp_files();
}

/// 不保存 session：存檔放在私有暫存目錄，正常結束或收到訊號都會刪除。
#[test]
fn unsaved_session_uses_a_private_directory_that_is_removed() {
    let env = Env::new();
    let run = follow_up_args(&env);
    let path = saved_path(&run.exec(0).stdout);
    assert!(path.starts_with(env.at("tmp").canonicalize().unwrap()), "{}", path.display());
    assert!(!run.result(1).1, "{}", run.result(1).0);
    assert!(env.saved_files().is_empty());
    env.assert_no_temp_files();

    // 互動模式停在提示列時不在 turn 內，訊號走預設處置。
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        let env = Env::new();
        let mut child = env.spawn(&["--interactive", "--no-session-persistence", "go"], |turn, _| (turn == 0).then(|| bash(&repeat(40_000))));
        sa314_support::wait_for("回合結束", || child.stdout().contains("DONE").then_some(()));
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert_eq!(env.temp_files().len(), 1);
        child.signal(signal);
        assert_eq!(std::os::unix::process::ExitStatusExt::signal(&child.wait()), Some(signal));
        env.assert_no_temp_files();
    }
}

/// 停用背景任務時，逾時照舊停止，沒有殘留的子行程、工作檔與存檔，ommd 繼續執行。
#[test]
fn timeout_leaves_nothing_behind() {
    let env = Env::new().var("OMMD_BASH_TIMEOUT_SECS", "1").var("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS", "1");
    let run = env.print(&[], vec![bash("echo $$ > pid; exec yes aaaaaaaa"), bash("echo next")]);
    assert!(run.result(0).1);
    assert_eq!(run.exec(1).stdout, "next\n");
    let pid: i32 = std::fs::read_to_string(env.at("work/pid")).unwrap().trim().parse().unwrap();
    assert_ne!(unsafe { libc::kill(pid, 0) }, 0);
    assert!(env.saved_files().is_empty());
    env.assert_no_temp_files();
}

fn follow_up_args(env: &Env) -> Run {
    env.print_with(&["--no-session-persistence"], |turn, results| match turn {
        0 => Some(bash(&positions(200_000))),
        1 => Some(read(&saved_path(&sa314_support::exec(&results[0].0).stdout))),
        _ => None,
    })
}
