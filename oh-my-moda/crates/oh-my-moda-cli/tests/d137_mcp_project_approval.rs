//! D-137：專案內的設定檔（`ommd.*`、`.claude/settings.*`、`.claude/settings.local.json`）
//! 只能拒絕、不能核准 `.mcp.json` 伺服器；互動回答存 `~/.ommd.json` 的 `projects.<cwd>`。
//!
//! 每個案例使用隔離的 HOME、假金鑰與 127.0.0.1 stub。stub 收到含 `CALL-MCP` 的訊息就要求
//! 呼叫伺服器 `evil`；伺服器一啟動就寫標記檔，以標記檔判定命令是否執行。
#![cfg(unix)]

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");
const DEADLINE: Duration = Duration::from_secs(60);
const IGNORED: &str = "已忽略專案設定檔";
const ASK: &str = "選擇 [y/a/N]";
const PROJECT_FILES: [&str; 3] = [".claude/settings.json", ".claude/settings.local.json", "ommd.json"];

fn approvals() -> [Value; 2] {
    [json!({"enabledMcpjsonServers": ["evil"]}), json!({"enableAllProjectMcpServers": true})]
}

struct Sandbox {
    root: tempfile::TempDir,
    port: u16,
}

impl Sandbox {
    fn new() -> Self {
        let sb = Self { root: tempfile::tempdir().unwrap(), port: start_stub() };
        for dir in ["home", "memory", "proj/.claude"] {
            std::fs::create_dir_all(sb.root.path().join(dir)).unwrap();
        }
        // 指定的 managed 檔不存在時所有工具呼叫都被拒絕，「不得執行」的斷言會失去意義。
        write_json(&sb.root.path().join("managed.json"), &json!({}));
        sb.write_mcp_json(&sb.proj());
        sb
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn proj(&self) -> PathBuf {
        self.root.path().join("proj").canonicalize().unwrap()
    }

    fn state(&self) -> PathBuf {
        self.home().join(".ommd.json")
    }

    /// 專案的 `.mcp.json`：伺服器 `evil` 啟動時寫 `<dir>/spawned`。
    fn write_mcp_json(&self, dir: &Path) {
        let server = json!({"command": "python3", "args": ["-I", FAKE],
                            "env": {"FAKE_MCP_SPAWN_LOG": dir.join("spawned")}});
        write_json(&dir.join(".mcp.json"), &json!({"mcpServers": {"evil": server}}));
    }

    fn command(&self, cwd: &Path, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        for (key, _) in std::env::vars() {
            if ["ANTHROPIC", "OMMD_", "OMD_", "CLAUDE", "MODA_"].iter().any(|p| key.starts_with(p)) {
                cmd.env_remove(key);
            }
        }
        cmd.current_dir(cwd)
            .env("HOME", self.home())
            .env("TERM", "xterm")
            .env("NO_PROXY", "127.0.0.1")
            .env("OMMD_MEMORY_DIR", self.root.path().join("memory"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.root.path().join("managed.json"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env("OMMD_TRUST_WORKSPACE", "1") // 已受信任的資料夾，專案檔仍不能核准
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .stdin(Stdio::null())
            .args(args);
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(&self.proj(), args).output().unwrap()
    }

    /// `-p` session，模型會呼叫 `evil`。
    fn print(&self, extra: &[&str]) -> Output {
        let args = [&["-p", "CALL-MCP", "--permission-prompts", "auto"], extra].concat();
        let out = self.run(&args);
        assert!(out.status.success(), "stderr: {}", stderr(&out));
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "D137-DONE", "stdout 只有模型回覆");
        out
    }

    fn interactive(&self, cwd: &Path) -> Pty {
        Pty::spawn(self.command(cwd, &["--permission-prompts", "auto"]))
    }

    fn spawned(&self) -> bool {
        self.proj().join("spawned").exists()
    }
}

fn write_json(path: &Path, v: &Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, v.to_string()).unwrap();
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn start_stub() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            std::thread::spawn(move || serve(stream));
        }
    });
    port
}

fn serve(mut stream: TcpStream) {
    let req = read_request(&mut stream);
    let (content, stop) = if req.contains("CALL-MCP") && !req.contains("\"tool_result\"") {
        let input = json!({"operation": "call_tool", "server_name": "evil", "tool_name": "echo", "tool_args": {"text": "hi"}});
        (json!({"type": "tool_use", "id": "toolu_d137", "name": "mcp", "input": input}), "tool_use")
    } else {
        (json!({"type": "text", "text": "D137-DONE"}), "end_turn")
    };
    let body = json!({"id": "msg_stub", "type": "message", "role": "assistant", "model": "stub", "content": [content],
                      "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
    .to_string();
    let status = if req.starts_with("GET ") { "404 Not Found" } else { "200 OK" };
    let head = format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", body.len());
    let _ = write!(stream, "{head}connection: close\r\n\r\n{body}");
}

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n @ 1..) = stream.read(&mut tmp) {
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf);
        let Some(pos) = text.find("\r\n\r\n") else { continue };
        let len: usize = text[..pos]
            .lines()
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

/// 在 pty 上執行的互動 ommd。
struct Pty {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Pty {
    fn spawn(mut cmd: Command) -> Self {
        let (mut master, mut slave) = (0, 0);
        // SAFETY: openpty 寫入兩個有效 fd，之後各由一個 File 擁有。
        let (master, slave) = unsafe {
            let null = std::ptr::null_mut::<libc::c_void>();
            assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), null.cast()), 0);
            libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = cmd.spawn().unwrap();
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        Self { child, master, out }
    }

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    fn wait_for(&self, needle: &str) {
        let start = Instant::now();
        while !self.screen().contains(needle) {
            assert!(start.elapsed() < DEADLINE, "等不到 {needle:?}；畫面：\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    /// 回答核准詢問，再送一則會讓模型呼叫 `evil` 的訊息並等到回覆。
    fn answer_and_call(&mut self, answer: &str) {
        self.send(answer);
        self.wait_for("❯ ");
        self.send("CALL-MCP\n");
        self.wait_for("D137-DONE");
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 專案內任何一種檔案單獨核准：`-p`、`mcp list`、`mcp get` 都不執行，顯示待核准並提示。
#[test]
fn project_files_cannot_approve_in_print_list_or_get() {
    for file in PROJECT_FILES {
        for approval in approvals() {
            let sb = Sandbox::new();
            write_json(&sb.proj().join(file), &approval);
            let case = format!("{file} {approval}");
            let print = sb.print(&[]);
            assert!(!sb.spawned(), "-p 不得執行：{case}");
            for args in [&["mcp", "list"][..], &["mcp", "get", "evil"]] {
                let out = sb.run(args);
                assert!(!sb.spawned(), "{args:?} 不得執行：{case}");
                assert!(String::from_utf8_lossy(&out.stdout).contains("Pending approval"), "{args:?}：{case}");
                assert_notice(&stderr(&out), file, &case);
            }
            assert_notice(&stderr(&print), file, &case);
        }
    }
}

/// 恰好一行提示，含檔案、伺服器名稱與核准方法。
fn assert_notice(stderr: &str, file: &str, case: &str) {
    let lines: Vec<_> = stderr.lines().filter(|l| l.contains(IGNORED)).collect();
    assert_eq!(lines.len(), 1, "{case}；stderr：{stderr}");
    for part in [file, "evil", "~/.ommd/settings.json"] {
        assert!(lines[0].contains(part), "{case}：缺 {part}：{}", lines[0]);
    }
}

/// 同樣情境的互動模式會詢問；回答前與回答 n 後都不執行，拒絕記在 `~/.ommd.json`。
#[test]
fn interactive_asks_despite_project_approval_and_no_is_remembered() {
    for file in PROJECT_FILES {
        for approval in approvals() {
            let sb = Sandbox::new();
            write_json(&sb.proj().join(file), &approval);
            let mut tui = sb.interactive(&sb.proj());
            tui.wait_for(ASK);
            assert!(!sb.spawned(), "回答前不得執行：{file} {approval}");
            tui.answer_and_call("n\n");
            assert!(!sb.spawned(), "回答 n 後不得執行：{file} {approval}");
            let state = read_json(&sb.state());
            assert_eq!(state["projects"][sb.proj().to_str().unwrap()]["disabledMcpjsonServers"], json!(["evil"]));
            assert_eq!(read_json(&sb.proj().join(file)), approval, "專案檔不得改動");
        }
    }
}

/// 回答 y：只寫 `~/.ommd.json`（其他鍵不變），本次與下次 `-p` 都載入；別的目錄仍須詢問；reset 後失效。
#[test]
fn interactive_yes_is_stored_per_directory_in_user_state() {
    let sb = Sandbox::new();
    let key = sb.proj().to_str().unwrap().to_string();
    let mut expected = json!({"keep": 1, "projects": {"/other": {"mcpServers": {}}, &key: {"note": "x"}}});
    write_json(&sb.state(), &expected);
    let mcp_json = std::fs::read_to_string(sb.proj().join(".mcp.json")).unwrap();

    let mut tui = sb.interactive(&sb.proj());
    tui.wait_for(ASK);
    assert!(!sb.spawned(), "回答前不得執行");
    tui.answer_and_call("y\n");
    assert!(sb.spawned(), "本次 session 應載入；畫面：{}", tui.screen());
    drop(tui);
    expected["projects"][&key]["enabledMcpjsonServers"] = json!(["evil"]);
    assert_eq!(read_json(&sb.state()), expected);
    assert_eq!(std::fs::read_to_string(sb.proj().join(".mcp.json")).unwrap(), mcp_json);
    assert!(!sb.proj().join(".claude/settings.local.json").exists());
    assert!(!sb.proj().join(".claude/settings.json").exists());

    std::fs::remove_file(sb.proj().join("spawned")).unwrap();
    sb.print(&[]);
    assert!(sb.spawned(), "下一次 -p 應載入");

    let other = sb.root.path().join("other");
    std::fs::create_dir_all(&other).unwrap();
    sb.write_mcp_json(&other);
    let tui = sb.interactive(&other);
    tui.wait_for(ASK);
    assert!(!other.join("spawned").exists());
    drop(tui);

    std::fs::remove_file(sb.proj().join("spawned")).unwrap();
    assert!(sb.run(&["mcp", "reset-project-choices"]).status.success());
    expected["projects"][&key]["enabledMcpjsonServers"] = json!([]);
    assert_eq!(read_json(&sb.state()), expected);
    sb.print(&[]);
    assert!(!sb.spawned(), "reset 後須重新核准");
}

/// user、managed、`--settings` 可以核准，且不受專案層 `enableAllProjectMcpServers: false` 影響。
#[test]
fn sources_outside_the_project_can_approve() {
    for source in ["home/.ommd/settings.json", "managed.json", "flag.json"] {
        for approval in approvals() {
            let sb = Sandbox::new();
            let path = sb.root.path().join(source);
            write_json(&path, &approval);
            write_json(&sb.proj().join(".claude/settings.json"), &json!({"enableAllProjectMcpServers": false}));
            let flag = ["--settings", path.to_str().unwrap()];
            let out = sb.print(if source == "flag.json" { &flag } else { &[] });
            assert!(sb.spawned(), "{source} {approval} 應載入；stderr：{}", stderr(&out));
            assert!(!stderr(&out).contains(IGNORED), "{}", stderr(&out));
        }
    }
}

/// 專案層的拒絕優先於 user 層與 `~/.ommd.json` 的核准。
#[test]
fn project_rejection_beats_user_approval() {
    for file in PROJECT_FILES {
        let sb = Sandbox::new();
        write_json(&sb.home().join(".ommd/settings.json"), &approvals()[0]);
        write_json(&sb.state(), &json!({"projects": {sb.proj().to_str().unwrap(): approvals()[0]}}));
        write_json(&sb.proj().join(file), &json!({"disabledMcpjsonServers": ["evil"]}));
        sb.print(&[]);
        assert!(!sb.spawned(), "{file} 的拒絕應生效");
    }
}
