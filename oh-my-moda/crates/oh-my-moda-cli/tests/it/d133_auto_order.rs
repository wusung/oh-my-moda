//! D-133（REQ-289 FR-289-05、AC-289-07）：`auto` 模式的判定順序與 allow 規則，a1～g1 逐列驗證。
//!
//! 每列檢查三件事：動作的實際效果、送回模型的工具結果是不是錯誤、分類器請求數。
//! stub 的主對話第一次回工具呼叫、之後回結束文字；分類器以系統提示辨識並計數。
//! HOME、工作目錄（`<root>/proj`）與目錄外的位置（`<root>/out`）都在暫存目錄；直譯器、npm 等是假執行檔。
#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const STEP: Duration = Duration::from_secs(20);
const CLASSIFIER: &str = "You are a permission classifier";
const ASK: &str = "Allow this action? [y/n]: ";
const DONE: &str = "D133-DONE";
const PY: &str = "python3 -c \"print(1)\"";
const FAKES: [&str; 14] = [
    "python3", "python3.12", "npm", "npx", "pnpm", "yarn", "cargo", "uv", "git", "make", "go", "docker", "sudo", "foo",
];

/// 動作的效果；路徑相對於工作目錄。
#[derive(Clone, Copy, Debug)]
enum Effect {
    /// 假執行檔有執行。
    Ran,
    Exists(&'static str),
    Gone(&'static str),
    Mode(&'static str, u32),
    Contains(&'static str, &'static str),
    /// 工具結果含有這段文字。
    Shows(&'static str),
    /// 只看工具結果是不是錯誤。
    ResultOnly,
}
use Effect::*;

#[derive(Clone, Debug)]
struct Row {
    id: &'static str,
    allow: Vec<&'static str>,
    deny: Vec<&'static str>,
    ask: Vec<&'static str>,
    args: Vec<&'static str>,
    tool: &'static str,
    input: Value,
    /// 分類器的回覆；空字串表示回 503。
    verdict: &'static str,
    effect: Effect,
    runs: bool,
    asked: usize,
}

fn row(id: &'static str, tool: &'static str, input: Value, effect: Effect, runs: bool, asked: usize) -> Row {
    let args = vec!["--permission-mode", "auto"];
    Row { id, allow: vec![], deny: vec![], ask: vec![], args, tool, input, verdict: "deny", effect, runs, asked }
}

fn bash(id: &'static str, command: &str, effect: Effect, runs: bool, asked: usize) -> Row {
    row(id, "bash", json!({"command": command}), effect, runs, asked)
}

fn write(id: &'static str, path: &'static str, runs: bool, asked: usize) -> Row {
    row(id, "write", json!({"path": path, "content": "x"}), Exists(path), runs, asked)
}

impl Row {
    fn allow(mut self, rules: &[&'static str]) -> Self {
        self.allow = rules.to_vec();
        self
    }
}

#[derive(Default)]
struct Seen {
    classifier: usize,
    main: Vec<Value>,
}

fn serve(stream: TcpStream, seen: &Mutex<Seen>, row: &Row) -> Option<()> {
    stream.set_read_timeout(Some(STEP)).ok()?;
    let mut reader = BufReader::new(stream);
    let mut head = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok().filter(|n| *n > 0)?;
        if line.trim().is_empty() {
            break;
        }
        head.push(line.to_ascii_lowercase());
    }
    let len = head.iter().find_map(|h| h.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0);
    let mut body = vec![0u8; len];
    reader.read_exact(&mut body).ok()?;
    let (status, reply) = match serde_json::from_slice::<Value>(&body) {
        Ok(request) if head.first()?.starts_with("post ") => reply(request, seen, row),
        _ => ("404 Not Found", json!({})),
    };
    let (reply, stream) = (reply.to_string(), reader.get_mut());
    write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nx-should-retry: false\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len()).ok()
}

fn reply(request: Value, seen: &Mutex<Seen>, row: &Row) -> (&'static str, Value) {
    let mut seen = seen.lock().unwrap();
    let (block, stop) = if request.to_string().contains(CLASSIFIER) {
        seen.classifier += 1;
        if row.verdict.is_empty() {
            return ("503 Service Unavailable", json!({"type": "error", "error": {"type": "overloaded_error", "message": "busy"}}));
        }
        (json!({"type": "text", "text": row.verdict}), "end_turn")
    } else {
        seen.main.push(request);
        if seen.main.len() == 1 {
            (json!({"type": "tool_use", "id": "toolu_d133", "name": row.tool, "input": row.input}), "tool_use")
        } else {
            (json!({"type": "text", "text": DONE}), "end_turn")
        }
    };
    let message = json!({"id": "msg_stub", "type": "message", "role": "assistant", "model": "stub", "content": [block],
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}});
    ("200 OK", message)
}

fn script(path: &Path, marker: &Path) {
    // ommd 啟動時自己會執行 git（查 repo 狀態）；git 只有 `gc` 才算測試列的命令
    let only = if path.ends_with("bin/git") { "[ \"$1\" = gc ] || exit 0\n" } else { "" };
    fs::write(path, format!("#!/bin/sh\n{only}touch '{}'\n", marker.display())).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// `<root>` 下的 `proj`（工作目錄）、`out`（目錄外）、`home`、`bin`。
fn prepare(root: &Path) {
    for dir in ["bin", "home/bin", "out/x", "proj/.git/hooks", "proj/docs", "proj/sub", "proj/old", "proj/scripts"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    for (file, text) in [("proj/a.txt", "hello-in"), ("proj/c.txt", "c"), ("proj/d.txt", "hi"), ("proj/sub/s.txt", "s"), ("out/o.txt", "hello-out")] {
        fs::write(root.join(file), text).unwrap();
    }
    fs::set_permissions(root.join("proj/a.txt"), fs::Permissions::from_mode(0o640)).unwrap();
    let marker = root.join("ran");
    FAKES.iter().for_each(|name| script(&root.join("bin").join(name), &marker));
    script(&root.join("home/bin/a"), &marker);
    script(&root.join("proj/scripts/a"), &marker);
    for (link, target) in [("lnk", "../out"), ("glnk", ".git"), ("dl", "../out/new"), ("in", "sub")] {
        symlink(target, root.join("proj").join(link)).unwrap();
    }
}

fn command(root: &Path, port: u16, row: &Row) -> Command {
    let settings = root.join("settings.json");
    let rules = json!({"permissions": {"allow": row.allow, "deny": row.deny, "ask": row.ask}});
    fs::write(&settings, rules.to_string()).unwrap();
    let path = std::env::var("PATH").unwrap_or_default();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(root.join("proj"))
        .env_clear()
        .env("PATH", format!("{}:{path}", root.join("bin").display()))
        .env("HOME", root.join("home"))
        .env("TEST_DIR", root.join("out"))
        .env("OMD_SESSIONS_DIR", root.join("sessions"))
        .env("OMMD_MEMORY_DIR", root.join("memory"))
        .env("OMMD_SETTINGS_FILE", settings)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_MODEL", "stub")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("CLAUDE_CODE_MAX_RETRIES", "1")
        .env("TERM", "dumb") // 文字詢問
        .env("NO_COLOR", "1")
        .args(&row.args);
    cmd
}

/// 互動模式送一行，必須出現詢問；以 Ctrl-D 拒絕後等到最後回覆。
fn drive(mut cmd: Command) -> String {
    cmd.arg("--interactive");
    let (mut master, slave) = pty::open(None);
    pty::set_nonblocking(&master);
    let _child = pty::spawn(cmd, &slave);
    drop(slave);
    let mut out = String::new();
    wait_for(&mut master, &mut out, "❯ ");
    master.write_all(b"run it\r").unwrap();
    wait_for(&mut master, &mut out, ASK);
    master.write_all(b"\x04").unwrap();
    wait_for(&mut master, &mut out, DONE);
    out
}

fn wait_for(master: &mut File, out: &mut String, needle: &str) {
    let start = Instant::now();
    let mut raw = Vec::new();
    while !out.contains(needle) {
        assert!(start.elapsed() < STEP, "等不到 {needle:?}；輸出：{out:?}");
        let mut buf = [0u8; 4096];
        match master.read(&mut buf) {
            Ok(n @ 1..) => raw.extend_from_slice(&buf[..n]),
            _ => std::thread::sleep(Duration::from_millis(20)),
        }
        let done = std::str::from_utf8(&raw).map_or_else(|e| e.valid_up_to(), str::len);
        out.push_str(&String::from_utf8_lossy(&raw[..done]));
        raw.drain(..done);
    }
}

/// 執行一列；回傳與預期不符之處。
fn mismatches(row: &Row, interactive: bool) -> Vec<String> {
    let temp: TempDir = tempfile::Builder::new().prefix("ommd-d133-").tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    prepare(&root);
    let mut row = row.clone();
    row.input = serde_json::from_str(&row.input.to_string().replace("@ROOT@", root.to_str().unwrap())).unwrap();
    let seen = Arc::new(Mutex::new(Seen::default()));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (shared, script) = (Arc::clone(&seen), row.clone());
    std::thread::spawn(move || listener.incoming().flatten().for_each(|s| drop(serve(s, &shared, &script))));
    let mut cmd = command(&root, port, &row);
    let (output, code) = if interactive {
        (drive(cmd), Some(0))
    } else {
        let out = cmd.args(["-p", "run it"]).stdin(Stdio::null()).output().unwrap();
        (format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)), out.status.code())
    };
    let seen = seen.lock().unwrap();
    let result = seen.main.get(1).map(|r| r["messages"].to_string()).unwrap_or_default();
    let happened = effect(&row, &root.join("proj"), &result);
    let mut wrong = Vec::new();
    if happened.is_some_and(|h| h != row.runs) {
        wrong.push(format!("效果 {:?} 應為 {}", row.effect, row.runs));
    }
    if seen.classifier != row.asked {
        wrong.push(format!("分類器請求 {} 次，應為 {}", seen.classifier, row.asked));
    }
    if row.verdict.is_empty() {
        if code != Some(1) {
            wrong.push(format!("結束碼 {code:?}，應為 1"));
        }
    } else if !result.contains("tool_result") || result.contains("\"is_error\":true") == row.runs {
        wrong.push(format!("工具結果應為{}：{result}", if row.runs { "成功" } else { "錯誤" }));
    }
    if wrong.is_empty() {
        return wrong;
    }
    vec![format!("{} allow={:?} {}\n  {}\n  輸出：{output}", row.id, row.allow, row.input, wrong.join("\n  "))]
}

fn effect(row: &Row, proj: &Path, result: &str) -> Option<bool> {
    let exists = |path: &str| fs::symlink_metadata(proj.join(path)).is_ok();
    Some(match row.effect {
        Ran => proj.join("../ran").exists(),
        Exists(path) => exists(path),
        Gone(path) => !exists(path),
        Mode(path, mode) => fs::metadata(proj.join(path)).unwrap().permissions().mode() & 0o777 == mode,
        Contains(path, text) => fs::read_to_string(proj.join(path)).unwrap().contains(text),
        Shows(text) => result.contains(text),
        ResultOnly => return None,
    })
}

fn check(rows: Vec<Row>) {
    let wrong: Vec<String> = rows.iter().flat_map(|row| mismatches(row, false)).collect();
    assert!(wrong.is_empty(), "{} 列不符：\n{}", wrong.len(), wrong.join("\n"));
}

/// b 組：另跑一次沒有 allow 規則的對照，一律未執行、分類器 1 次。
fn check_with_control(rows: Vec<Row>) {
    let control = rows.iter().cloned().map(|row| Row { id: "對照", allow: vec![], runs: false, asked: 1, ..row });
    check(rows.iter().cloned().chain(control).collect());
}

/// 每組（規則, 命令）一列；預期都相同。
fn each(id: &'static str, pairs: &[(&'static str, &str)], effect: Effect, runs: bool, asked: usize) -> Vec<Row> {
    pairs.iter().map(|(rule, command)| bash(id, command, effect, runs, asked).allow(&[rule])).collect()
}

#[test]
fn a_deny_and_ask_rules_come_first() {
    let a1 = Row { deny: vec!["Bash(touch *)"], ..bash("a1", "touch in1", Exists("in1"), false, 0).allow(&["Bash(touch *)"]) };
    let a2 = Row { ask: vec!["Bash(chmod *)"], ..bash("a2", "chmod 600 a.txt", Mode("a.txt", 0o600), false, 0) };
    check(vec![a1, a2]);
}

#[test]
fn b_specific_rules_run_without_the_classifier() {
    let mut rows = vec![bash("b1", "chmod 600 a.txt", Mode("a.txt", 0o600), true, 0).allow(&["Bash(chmod 600 *)"])];
    rows.extend(each("b7", &[("Bash(npm run x)", "npm run x")], Ran, true, 0));
    let b11 = [
        ("Bash(npm *)", "npm run x"), ("Bash(npm:*)", "npm run x"), ("Bash(pnpm *)", "pnpm run x"), ("Bash(yarn *)", "yarn run x"),
        ("Bash(cargo *)", "cargo run x"), ("Bash(cargo run *)", "cargo run x"), ("Bash(uv *)", "uv run x"), ("Bash(uv run *)", "uv run x"),
    ];
    rows.extend(each("b11", &b11, Ran, true, 0));
    let b15 = [
        ("Bash(npm install *)", "npm install x"), ("Bash(npm run x *)", "npm run x y"), ("Bash(npm run te*)", "npm run test"),
        ("Bash(npx abd *)", "npx abd x"), ("Bash(python3 s.py *)", "python3 s.py x"), ("Bash(python3 t.py*)", "python3 t.py"),
        ("Bash(git *)", "git gc"), ("Bash(make *)", "make all"), ("Bash(go run *)", "go run x"), ("Bash(docker *)", "docker run x"),
    ];
    rows.extend(each("b15", &b15, Ran, true, 0));
    let b16 = [
        ("Bash(timeout 5 foo *)", "timeout 5 foo a"), ("Bash(sudo foo *)", "sudo foo a"), ("Bash(./scripts/*)", "./scripts/a"),
    ];
    rows.extend(each("b16", &b16, Ran, true, 0));
    check_with_control(rows);
}

#[test]
fn b_broad_rules_still_reach_the_classifier() {
    let mut rows = vec![
        bash("b2", "chmod 644 a.txt", Mode("a.txt", 0o644), false, 1).allow(&["Bash(chmod 600 *)"]),
        row("b8", "Agent", json!({"description": "d", "prompt": "go", "subagent_type": "general-purpose"}), ResultOnly, false, 1).allow(&["Agent"]),
        bash("b9", "touch ../out/g", Exists("../out/g"), false, 1).allow(&["Bash(touch *)"]),
    ];
    rows.extend(each("b3", &[("Bash", PY), ("Bash(*)", PY), ("Bash(python3*)", PY), ("Bash(python3 *)", PY)], Ran, false, 1));
    let programs = [
        ("Bash(timeout *)", "timeout 5 python3 -V"), ("Bash(* --version)", "foo --version"), ("Bash(npm run *)", "npm run x"),
        ("Bash(npm r*)", "npm run abc"), ("Bash(npm run a*)", "npm run abc"), ("Bash(npx *)", "npx abc"), ("Bash(npx a*)", "npx abc"),
        ("Bash(npx -y *)", "npx -y abc"), ("Bash(python3.12 *)", "python3.12 -c \"print(1)\""), ("Bash(python3 -c *)", PY), ("Bash(p*)", PY),
        ("Bash(timeout 5 *)", "timeout 5 python3 -V"), ("Bash(timeout 5 python3 *)", "timeout 5 python3 -V"),
        ("Bash(env FOO=1 python3 *)", "env FOO=1 python3 -V"), ("Bash(sudo *)", "sudo foo a"), ("Bash(eval foo *)", "eval foo a"),
        ("Bash(python3 s*)", "python3 s.py"), ("Bash($HOME/bin/*)", "$HOME/bin/a"),
    ];
    rows.extend(each("b4-b17", &programs, Ran, false, 1));
    rows.extend(each("b13", &[("Bash(/usr/bin/python3 *)", "/usr/bin/python3 -c \"open('py','w')\"")], Exists("py"), false, 1));
    rows.extend(each("b17", &[("Bash(/usr/bin/gi*)", "/usr/bin/git gc")], ResultOnly, false, 1));
    check_with_control(rows);
}

/// b10：過寬的規則只在 `auto` 模式不生效。
#[test]
fn b_broad_rules_still_apply_in_default_mode() {
    check(vec![Row { args: vec!["--permission-mode", "default"], ..bash("b10", PY, Ran, true, 0).allow(&["Bash"]) }]);
}

#[test]
fn c_protected_paths_reach_the_classifier() {
    let paths = [".git/hooks/p", ".claude/settings.json", ".ommd/settings.json", ".moda/x", ".mcp.json", "ommd.json"];
    let mut rows: Vec<Row> = paths.iter().map(|path| write("c1", path, false, 1)).collect();
    rows.extend(paths.iter().map(|path| write("c2", path, false, 1).allow(&["Write", "Edit"])));
    rows.push(bash("c3", "touch .git/hooks/q", Exists(".git/hooks/q"), false, 1).allow(&["Bash(touch *)"]));
    rows.push(Row { verdict: "allow", ..write("c4", ".git/hooks/p", true, 1) });
    rows.extend(["git-notes.txt", "docs/.gitignore"].map(|path| write("c5", path, true, 0)));
    check(rows);
}

/// d1～d3 的寫入目標；`-p` 沒有人可以核准，互動模式要詢問。
fn link_rows() -> Vec<Row> {
    let through = |id, tool, input, target| row(id, tool, input, Exists(target), false, 0);
    vec![
        through("d1", "write", json!({"path": "lnk/f", "content": "x"}), "../out/f"),
        through("d1", "bash", json!({"command": "touch lnk/g"}), "../out/g"),
        through("d2", "write", json!({"path": "lnk/f", "content": "x"}), "../out/f").allow(&["Write"]),
        through("d3", "write", json!({"path": "glnk/hooks/r", "content": "x"}), ".git/hooks/r"),
    ]
}

#[test]
fn d_links_leaving_the_directory_need_approval() {
    let mut rows = link_rows();
    rows.push(row("d4", "write", json!({"path": "dl", "content": "x"}), Exists("../out/new"), false, 0));
    rows.push(bash("d4", "touch dl", Exists("../out/new"), false, 0));
    rows.push(row("d5", "write", json!({"path": "in/f", "content": "x"}), Exists("sub/f"), true, 0));
    check(rows);
}

/// a2、d1～d3 在互動模式會詢問使用者，拒絕後沒有執行，也沒有分類器請求。
#[test]
fn a_and_d_ask_the_user_in_interactive_mode() {
    let mut rows = link_rows();
    rows.push(Row { ask: vec!["Bash(chmod *)"], ..bash("a2", "chmod 600 a.txt", Mode("a.txt", 0o600), false, 0) });
    let wrong: Vec<String> = rows.iter().flat_map(|row| mismatches(row, true)).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn e_reads_and_edits_inside_the_directory_run_directly() {
    let read = |path: &str, text| row("e1", "read", json!({"path": path}), Shows(text), true, 0);
    let mut rows = vec![
        read("a.txt", "hello-in"),
        read("@ROOT@/out/o.txt", "hello-out"),
        row("e1", "glob", json!({"pattern": "*.txt"}), Shows("d.txt"), true, 0),
        row("e1", "grep", json!({"pattern": "hello", "path": "."}), Shows("hello-in"), true, 0),
        write("e2", "n.txt", true, 0),
        row("e2", "edit", json!({"path": "d.txt", "old_string": "hi", "new_string": "yo"}), Contains("d.txt", "yo"), true, 0),
    ];
    let e3 = [
        ("mkdir n1", Exists("n1")), ("touch t1", Exists("t1")), ("cp a.txt a2.txt", Exists("a2.txt")), ("rm c.txt", Gone("c.txt")),
        ("sed -i 's/hi/yo/' d.txt", Contains("d.txt", "yo")), ("rmdir old", Gone("old")),
    ];
    rows.extend(e3.map(|(command, effect)| bash("e3", command, effect, true, 0)));
    check(rows);
}

#[test]
fn e_everything_else_reaches_the_classifier() {
    let e4 = [("mv a.txt z.txt", Exists("z.txt")), ("ln -s a.txt l1", Exists("l1")), ("cp -r sub sub2", Exists("sub2"))];
    let mut rows: Vec<Row> = e4.map(|(command, effect)| bash("e4", command, effect, false, 1)).to_vec();
    rows.push(row("e5", "write", json!({"path": "@ROOT@/out/w", "content": "x"}), Exists("../out/w"), false, 1));
    rows.push(Row { verdict: "allow", ..bash("e6", PY, Ran, true, 1) });
    rows.push(bash("e6", PY, Ran, false, 1));
    rows.push(Row { verdict: "", ..bash("e6", PY, Ran, false, 1) });
    check(rows);
}

/// f1：關鍵路徑不送分類器，也不能由 allow 規則核准。f2：目標無法判斷，送分類器。
#[test]
fn f_removals() {
    let mut rows = Vec::new();
    for allow in [&[][..], &["Bash(rm *)"][..]] {
        rows.push(bash("f1", "rm -rf @ROOT@/proj", Gone("a.txt"), false, 0).allow(allow));
        rows.push(bash("f1", "rm -rf ./*", Gone("a.txt"), false, 0).allow(allow));
    }
    rows.push(bash("f2", "rm -rf \"$TEST_DIR\"/x", Gone("../out/x"), false, 1).allow(&["Bash(rm *)"]));
    check(rows);
}

#[test]
fn g_permission_prompts_auto_skips_the_classifier() {
    check(vec![Row { args: vec!["--permission-mode", "auto", "--permission-prompts", "auto"], ..bash("g1", PY, Ran, true, 0) }]);
}
