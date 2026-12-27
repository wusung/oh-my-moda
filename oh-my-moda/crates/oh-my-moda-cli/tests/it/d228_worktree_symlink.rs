//! D-228（REQ-189 FR-189-16、AC-189-13～16）：worktree 的位置以解析符號連結後的路徑判斷，
//! 不經 repo 內的連結進入專案外，也不在專案外建立任何內容。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::{Run, Sandbox, ENTER_NAME, ENTER_PATH, READY, THEN_EXIT, THEN_WRITE};
use std::os::unix::fs::symlink;
use std::process::Command;
use crate::d114_support;

const REFUSED_ENTER: &str = "Entering worktree outside .claude/worktrees/ not allowed";
const REFUSED_CREATE: &str = "Refusing to create worktree";
const ENTERED: &str = "Switched to existing worktree";
const CREATED: &str = "Created worktree";
/// 核准選單的第一個選項（REQ-316）。
const MENU: &str = "❯ 1. Yes";
const STATE: &str = ".enter_worktree_state.json";
const BYPASS: [&str; 2] = ["--permission-mode", "bypassPermissions"];

/// 已信任的 repo `proj`；`outside` 是專案外的空目錄。
fn sandbox() -> Sandbox {
    let mut sb = Sandbox::new();
    sb.repo("proj");
    std::fs::create_dir_all(sb.path("outside")).unwrap();
    std::fs::create_dir_all(sb.path("tmp")).unwrap();
    sb.env("OMMD_TRUST_WORKSPACE", "1");
    let tmp = sb.path("tmp");
    sb.env("OMMD_TMPDIR", tmp.to_str().unwrap());
    sb
}

fn link(sb: &Sandbox, target: &str, at: &str) {
    let at = sb.path(at);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    symlink(sb.path(target), at).unwrap();
}

fn add_worktree(sb: &Sandbox, branch: &str, at: &str) {
    sb.git("proj", &["worktree", "add", "-q", "-b", branch, sb.path(at).to_str().unwrap()]);
}

/// 以 `-p` 呼叫一次 `EnterWorktreeTool`。
#[track_caller]
fn call(sb: &Sandbox, marker: &str, value: &str) -> Run {
    let prompt = format!("{marker}{value};");
    let run = sb.run(&[&["-p", &prompt, "--output-format", "stream-json"], &BYPASS[..]].concat());
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    run
}

/// 目錄下的所有項目（不跟隨連結）。
fn tree(sb: &Sandbox, rel: &str) -> Vec<String> {
    let out = Command::new("find").arg(sb.path(rel)).output().unwrap();
    let mut lines: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().map(Into::into).collect();
    lines.sort();
    lines
}

fn branches(sb: &Sandbox) -> String {
    let out = Command::new("git").current_dir(sb.path("proj")).args(["for-each-ref", "refs/heads"]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// 使用者層的狀態檔記錄了 `worktree`（D-235）；每次 `-p` 是新會話，各有一個檔案。
fn recorded(sb: &Sandbox, worktree: &str) -> bool {
    let worktree = sb.path(worktree);
    states(sb).iter().any(|text| {
        let state: serde_json::Value = serde_json::from_str(text).unwrap();
        state["worktree"].as_str() == worktree.to_str()
    })
}

/// 所有會話的狀態檔內容。
fn states(sb: &Sandbox) -> Vec<String> {
    let Ok(files) = std::fs::read_dir(sb.path("home/.local/state/ommd/worktrees")) else { return Vec::new() };
    files.map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap()).collect()
}

/// 進入 `path` 被拒絕：訊息列出實際位置 `real`，沒有寫狀態檔。
#[track_caller]
fn assert_enter_refused(sb: &Sandbox, path: &str, real: &str) {
    let before = tree(sb, "outside");
    let run = call(sb, ENTER_PATH, path);
    assert!(run.stdout.contains(REFUSED_ENTER) && !run.stdout.contains(ENTERED), "{path}：{}", run.stdout);
    assert!(run.stdout.contains(sb.path(real).to_str().unwrap()), "{path}：{}", run.stdout);
    assert_eq!(tree(sb, "outside"), before, "{path}");
    assert_eq!(states(sb), Vec::<String>::new(), "{path}");
}

/// 執行 `run`，核對專案外的內容與分支都不變。
#[track_caller]
fn assert_leaves_nothing(sb: &Sandbox, run: impl FnOnce() -> Run) -> Run {
    let before = (tree(sb, "outside"), branches(sb));
    let run = run();
    assert_eq!((tree(sb, "outside"), branches(sb)), before, "{}{}", run.stdout, run.stderr);
    run
}

#[track_caller]
fn assert_create_refused(sb: &Sandbox, name: &str) {
    let run = assert_leaves_nothing(sb, || call(sb, ENTER_NAME, name));
    assert!(run.stdout.contains(REFUSED_CREATE) && !run.stdout.contains(CREATED), "{name}：{}", run.stdout);
}

/// `--worktree` 以結束碼 1 結束，沒有送出模型請求。
#[track_caller]
fn assert_flag_refused(sb: &Sandbox, name: &str) {
    let hits = sb.hits();
    let run = assert_leaves_nothing(sb, || sb.run(&["-p", "hi", "--worktree", name]));
    assert_eq!((run.code, sb.hits()), (Some(1), hits), "{}", run.stderr);
    assert!(run.stderr.contains(REFUSED_CREATE), "{}", run.stderr);
}

#[track_caller]
fn assert_entered(sb: &Sandbox, path: &str, real: &str) {
    let run = call(sb, ENTER_PATH, path);
    assert!(run.stdout.contains(ENTERED), "{path}：{}", run.stdout);
    assert!(recorded(sb, real), "{path}：{:?}", states(sb));
}

#[track_caller]
fn assert_created(sb: &Sandbox, name: &str, real: &str) {
    let run = call(sb, ENTER_NAME, name);
    assert!(run.stdout.contains(CREATED), "{name}：{}", run.stdout);
    assert!(sb.path(real).join("a.txt").exists(), "{name}：{}", run.stdout);
    assert!(recorded(sb, real), "{name}：{:?}", states(sb));
}

#[track_caller]
fn assert_flag_created(sb: &Sandbox, name: &str) {
    let run = sb.run(&["-p", "hi", "--worktree", name]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let worktree = format!("proj/.ommd-worktrees/{name}");
    assert!(sb.path(&worktree).join("a.txt").exists() && recorded(sb, &worktree), "{}", run.stderr);
}

// ---- L1（AC-189-13） ----

#[test]
fn l1_link_to_an_outside_worktree_is_refused() {
    let sb = sandbox();
    add_worktree(&sb, "ext", "outside/wt");
    link(&sb, "outside/wt", "proj/.claude/worktrees/evil");
    assert_enter_refused(&sb, ".claude/worktrees/evil", "outside/wt");
    assert_enter_refused(&sb, sb.path("proj/.claude/worktrees/evil").to_str().unwrap(), "outside/wt");
    assert_enter_refused(&sb, sb.path("outside/wt").to_str().unwrap(), "outside/wt");
}

#[test]
fn l1_real_worktree_is_entered() {
    let sb = sandbox();
    add_worktree(&sb, "legit", "proj/.claude/worktrees/legit");
    assert_entered(&sb, ".claude/worktrees/legit", "proj/.claude/worktrees/legit");
}

// ---- L2（AC-189-14） ----

#[track_caller]
fn assert_parent_link_refused(outside: &str, at: &str, worktrees: &str) {
    let sb = sandbox();
    let evil = format!("{worktrees}/evil");
    add_worktree(&sb, "ext", &evil);
    link(&sb, outside, at);
    assert_enter_refused(&sb, ".claude/worktrees/evil", &evil);
    assert_create_refused(&sb, "new");
}

#[test]
fn l2_dot_claude_link_is_refused() {
    assert_parent_link_refused("outside/dc", "proj/.claude", "outside/dc/worktrees");
}

#[test]
fn l2_worktrees_link_is_refused() {
    assert_parent_link_refused("outside/wts", "proj/.claude/worktrees", "outside/wts");
}

// ---- L3（AC-189-15） ----

#[test]
fn l3_preset_link_at_the_new_worktree_is_refused() {
    let sb = sandbox();
    link(&sb, "outside", "proj/.claude/worktrees/worktree-evil");
    assert_create_refused(&sb, "evil");
}

#[test]
fn l3_link_in_the_middle_of_the_name_is_refused() {
    let sb = sandbox();
    link(&sb, "outside", "proj/.claude/worktrees/worktree-a");
    assert_create_refused(&sb, "a/b");
}

#[test]
fn l3_dangling_link_is_refused() {
    let sb = sandbox();
    link(&sb, "outside/missing", "proj/.claude/worktrees/worktree-evil");
    link(&sb, "outside/missing", "proj/.claude/worktrees/worktree-a");
    assert_create_refused(&sb, "evil");
    assert_create_refused(&sb, "a/b");
}

/// 舊位置的狀態檔是指向專案外的連結：不再使用該位置（FR-189-17），照常建立，也不覆寫連結的目標。
#[test]
fn l3_old_state_file_link_is_not_written() {
    let sb = sandbox();
    sb.write("outside/victim", "keep");
    link(&sb, "outside/victim", &format!("proj/.claude/worktrees/{STATE}"));
    assert_created(&sb, "new", "proj/.claude/worktrees/worktree-new");
    assert_flag_created(&sb, "side");
    assert_eq!(std::fs::read_to_string(sb.path("outside/victim")).unwrap(), "keep");
}

// ---- L4（AC-189-16） ----

#[test]
fn l4_flag_refuses_linked_worktree_dir() {
    let sb = sandbox();
    link(&sb, "outside", "proj/.ommd-worktrees");
    assert_flag_refused(&sb, "evil");
}

#[test]
fn l4_flag_refuses_preset_link_at_the_new_worktree() {
    let sb = sandbox();
    link(&sb, "outside", "proj/.ommd-worktrees/evil");
    assert_flag_refused(&sb, "evil");
}

/// `--worktree` 不使用 `.claude/worktrees`；狀態檔移出 repo 後，它連到專案外也不受影響（FR-189-16 情況 D）。
#[test]
fn l4_flag_ignores_outside_claude_dir() {
    for at in ["proj/.claude", "proj/.claude/worktrees"] {
        let sb = sandbox();
        link(&sb, "outside", at);
        let before = tree(&sb, "outside");
        assert_flag_created(&sb, "side");
        assert_eq!(tree(&sb, "outside"), before, "{at}");
    }
}

// ---- L5（不誤擋） ----

#[test]
fn l5_missing_worktrees_dir_is_created() {
    let sb = sandbox();
    assert_created(&sb, "new", "proj/.claude/worktrees/worktree-new");
    let sb = sandbox();
    assert_created(&sb, "a/b", "proj/.claude/worktrees/worktree-a/b");
}

#[test]
fn l5_project_opened_through_a_link() {
    let mut sb = sandbox();
    add_worktree(&sb, "legit", "proj/.claude/worktrees/legit");
    link(&sb, "proj", "alias");
    sb.cwd("alias");
    let alias = sb.path("alias");
    sb.env("PWD", alias.to_str().unwrap());
    assert_entered(&sb, ".claude/worktrees/legit", "proj/.claude/worktrees/legit");
    assert_entered(&sb, sb.path("alias/.claude/worktrees/legit").to_str().unwrap(), "proj/.claude/worktrees/legit");
    assert_created(&sb, "new", "proj/.claude/worktrees/worktree-new");
    let run = sb.run(&["-p", "hi", "--worktree", "side"]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert!(sb.path("proj/.ommd-worktrees/side/a.txt").exists());
}

/// 在 linked worktree 內執行：新 worktree 建在該 worktree 之下。
#[test]
fn l5_from_a_linked_worktree() {
    let mut sb = sandbox();
    add_worktree(&sb, "linked", "linked");
    sb.cwd("linked");
    assert_created(&sb, "new", "linked/.claude/worktrees/worktree-new");
    assert_entered(&sb, ".claude/worktrees/worktree-new", "linked/.claude/worktrees/worktree-new");
    let run = sb.run(&["-p", "hi", "--worktree", "side"]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert!(recorded(&sb, "linked/.ommd-worktrees/side"), "{:?}", states(&sb));
}

#[test]
fn l5_link_to_a_directory_inside_the_project() {
    let sb = sandbox();
    std::fs::create_dir_all(sb.path("proj/wts")).unwrap();
    link(&sb, "proj/wts", "proj/.claude/worktrees");
    assert_created(&sb, "new", "proj/wts/worktree-new");
    assert_entered(&sb, ".claude/worktrees/worktree-new", "proj/wts/worktree-new");
}

// ---- L6（互動） ----

/// 在終端機送出 `prompt`，等到詢問是否進入後回答 `answer`，再等工具結果送回模型。
fn ask(sb: &Sandbox, prompt: &str, answer: &[u8], done: &str) -> String {
    let mut pty = Pty::start(sb, &BYPASS);
    pty.wait_text(READY);
    pty.send(prompt.as_bytes());
    std::thread::sleep(std::time::Duration::from_millis(300));
    pty.send(b"\r");
    pty.wait_text(MENU);
    std::thread::sleep(std::time::Duration::from_millis(300)); // 選單畫出的同時送達的按鍵不算回答
    assert!(!sb.requests().iter().any(|r| r.contains("tool_result")), "回答之前不得進入");
    pty.send(answer);
    d114_support::wait_for(done, || sb.requests().iter().any(|r| r.contains(done)));
    sb.requests().concat()
}

#[test]
fn l6_outside_link_asks_first() {
    for (answer, entered) in [(&b"\x04"[..], false), (b"1", true)] {
        let sb = sandbox();
        add_worktree(&sb, "ext", "outside/wt");
        link(&sb, "outside/wt", "proj/.claude/worktrees/evil");
        let done = if entered { ENTERED } else { REFUSED_ENTER };
        ask(&sb, &format!("{ENTER_PATH}.claude/worktrees/evil;"), answer, done);
        assert_eq!(recorded(&sb, "outside/wt"), entered, "{:?}", states(&sb));
    }
}

/// `.claude/worktrees` 連到專案外：同意後照常進入，寫入隔離有效，`ExitWorktree` 回到原目錄並保留該 worktree；
/// 專案外沒有出現狀態檔（AC-189-16）。
#[test]
fn l6_outside_worktrees_dir_is_not_written_and_can_be_left() {
    let sb = sandbox();
    add_worktree(&sb, "ext", "outside/wts/evil");
    add_worktree(&sb, "other", "other");
    link(&sb, "outside/wts", "proj/.claude/worktrees");
    let before = tree(&sb, "outside");
    let target = sb.path("other/new.txt");
    let prompt = format!("{ENTER_PATH}.claude/worktrees/evil; {THEN_WRITE}{}; {THEN_EXIT}", target.display());
    let returned = format!("Returned to original directory: {}", sb.path("proj").display());
    let requests = ask(&sb, &prompt, b"1", &returned);
    assert!(requests.contains(ENTERED) && requests.contains("worktree isolation blocks access"), "{requests}");
    assert!(!target.exists());
    assert_eq!(tree(&sb, "outside"), before, "worktree 保留，也沒有狀態檔");
}
