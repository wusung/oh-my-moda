//! D-140：`-p --permission-mode acceptEdits` 自動放行的檔案指令不得夾帶其他命令。
//! 127.0.0.1 stub＋假 token；HOME、cwd 與「外部」目錄都在同一個 tempdir 內；
//! 夾帶的命令只用 `touch` 建立標記檔。

use serde_json::{json, Value};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

/// 讀一個 HTTP 請求，回傳（是否 GET, body）。
fn read_request(stream: &TcpStream) -> (bool, String) {
    let mut reader = BufReader::new(stream);
    let (mut first, mut len) = (String::new(), 0usize);
    let _ = reader.read_line(&mut first);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    let _ = reader.read_exact(&mut body);
    (first.starts_with("GET "), String::from_utf8_lossy(&body).into_owned())
}

/// 第一輪送出全部 `commands`（bash 工具），之後回純文字。
fn start_stub(commands: Vec<String>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let (is_get, body) = read_request(&stream);
            let (status, reply) = if is_get {
                ("404 Not Found", json!({}))
            } else {
                let mut log = log.lock().unwrap();
                log.push(serde_json::from_str(&body).expect("json body"));
                let (content, stop) = if log.len() == 1 {
                    let uses = commands.iter().enumerate().map(|(i, c)| json!({"type":"tool_use","id":format!("t{i}"),"name":"bash","input":{"command":c}}));
                    (uses.collect::<Vec<_>>(), "tool_use")
                } else {
                    (vec![json!({"type":"text","text":"FINAL"})], "end_turn")
                };
                ("200 OK", json!({"id":"m","type":"message","role":"assistant","model":"moda","content":content,"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}}))
            };
            let reply = reply.to_string();
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len());
        }
    });
    (port, requests)
}

struct Env {
    base: TempDir,
}

impl Env {
    fn new() -> Self {
        let base = tempfile::Builder::new().prefix("ommd-d140-").tempdir().unwrap();
        let env = Env { base };
        for dir in ["home", "proj/bin", "outside", "extra"] {
            std::fs::create_dir_all(env.path(dir)).unwrap();
        }
        std::fs::write(env.path("proj/a.txt"), "a1\n").unwrap();
        std::fs::write(env.path("outside/secret"), "SECRET\n").unwrap();
        symlink("../outside", env.path("proj/lnk")).unwrap();
        env
    }
    fn path(&self, rel: &str) -> PathBuf {
        self.base.path().join(rel)
    }
    /// 建立可執行的假 `touch`：只留下標記檔 `outside/hijacked`。
    fn fake_touch(&self, rel: &str) {
        let marker = self.path("outside/hijacked");
        std::fs::write(self.path(rel), format!("#!/bin/sh\n: > '{}'\n", marker.display())).unwrap();
        std::fs::set_permissions(self.path(rel), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    /// tempdir 內所有項目（`home` 除外，ommd 會寫自己的狀態檔）。
    fn entries(&self) -> Vec<String> {
        let mut out = Vec::new();
        for dir in ["proj", "proj/bin", "outside", "extra"] {
            for e in std::fs::read_dir(self.path(dir)).unwrap() {
                out.push(format!("{dir}/{}", e.unwrap().file_name().into_string().unwrap()));
            }
        }
        out.sort();
        out
    }
    /// 執行一次 `-p`，回傳每個工具呼叫的（內容, is_error）；`path_prefix` 接在 PATH 前面。
    fn run(&self, extra: &[&str], path_prefix: &str, commands: &[&str]) -> Vec<(String, bool)> {
        let (port, requests) = start_stub(commands.iter().map(|c| c.to_string()).collect());
        let mut path = OsString::from(path_prefix);
        path.push(std::env::var_os("PATH").unwrap());
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        for key in ["OMMD_API_KEY", "MODA_API_KEY", "OMMD_SETTINGS_FILE", "OMMD_NONINTERACTIVE"] {
            cmd.env_remove(key);
        }
        let out = cmd
            .args(extra)
            .args(["--permission-mode", "acceptEdits", "--print", "test"])
            .current_dir(self.path("proj"))
            .env("HOME", self.path("home"))
            .env("PATH", path)
            .env("OMMD_MEMORY_DIR", self.path("home/memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
        let requests = requests.lock().unwrap();
        let messages = requests.get(1).expect("follow-up request")["messages"].as_array().unwrap().clone();
        let results: Vec<_> = messages
            .iter()
            .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
            .filter(|b| b["type"] == "tool_result")
            .map(|b| (b["content"].to_string(), b["is_error"] == true))
            .collect();
        assert_eq!(results.len(), commands.len(), "{results:?}");
        results
    }
    /// 每個命令都被權限層拒絕，工作目錄內外沒有任何新檔。
    fn assert_denied(&self, extra: &[&str], path_prefix: &str, commands: &[&str]) {
        let before = self.entries();
        let results = self.run(extra, path_prefix, commands);
        let ran: Vec<_> = commands.iter().zip(&results).filter(|(_, (text, err))| !err || !text.contains("needs approval")).collect();
        assert!(ran.is_empty(), "未被拒絕：{ran:#?}");
        assert_eq!(self.entries(), before);
        assert_eq!(std::fs::read_to_string(self.path("proj/a.txt")).unwrap(), "a1\n");
    }
}

/// 雙引號內的展開與命令替換；指令名稱含 `/`。
#[test]
fn expansions_and_command_paths_are_denied() {
    let env = Env::new();
    env.fake_touch("proj/touch");
    env.assert_denied(
        &[],
        "",
        &[
            "touch \"$(touch pwn1)\"",
            "touch \"`touch pwn2`\"",
            "touch \"$HOME/../outside/var\"",
            "touch \"${HOME}/../outside/var2\"",
            "./touch x",
            "/usr/bin/touch abs",
        ],
    );
}

/// sed 會執行命令、讀寫其他檔案，或腳本內容看不到的寫法。
#[test]
fn sed_exec_and_file_commands_are_denied() {
    let env = Env::new();
    std::fs::write(env.path("proj/s.sed"), "1e touch pwn-f\n").unwrap();
    env.assert_denied(
        &[],
        "",
        &[
            "sed '1e touch pwn3' a.txt",
            "sed 's/.*/touch pwn4/e' a.txt",
            "sed -n 'w lnk/x' a.txt",
            "sed -n 'w ../outside/y' a.txt",
            "sed -n 'w x' a.txt",
            "sed -n 's/a/b/w x' a.txt",
            "sed -n 'W x' a.txt",
            "sed 'r lnk/secret' a.txt",
            "sed 'R lnk/secret' a.txt",
            "sed -f s.sed a.txt",
            "sed -fs.sed a.txt",
            "sed -nf s.sed a.txt",
            "sed --file=s.sed a.txt",
            "sed --fil s.sed a.txt",
            "sed -e p -e '1e touch pwn5' a.txt",
            "sed -ne '1e touch pwn6' a.txt",
            "sed '--expression=1e touch pwn7' a.txt",
            "sed '--expr=1e touch pwn8' a.txt",
        ],
    );
}

/// `-i` 的備份字尾可把備份寫到別處。
#[test]
fn sed_backup_suffix_with_path_is_denied() {
    let env = Env::new();
    env.assert_denied(
        &[],
        "",
        &[
            "sed -i'lnk/*' s/a/b/ a.txt",
            "sed -i'../outside/*' s/a/b/ a.txt",
            "sed '--in-place=lnk/*' s/a/b/ a.txt",
            "sed '--in=bak_*' s/a/b/ a.txt",
        ],
    );
}

/// 指令名稱依 PATH 找到的執行檔在工作目錄（含 `--add-dir`）內。
#[test]
fn commands_resolved_inside_working_dirs_are_denied() {
    let env = Env::new();
    env.fake_touch("proj/bin/touch");
    env.fake_touch("extra/touch");
    env.fake_touch("proj/touch");
    let proj_bin = format!("{}:", env.path("proj/bin").display());
    let extra = env.path("extra");
    for prefix in [proj_bin.as_str(), "bin:", ":", ".:"] {
        env.assert_denied(&[], prefix, &["touch m"]);
    }
    env.assert_denied(&["--add-dir", extra.to_str().unwrap()], &format!("{}:", extra.display()), &["touch m"]);
}

/// 正例照常放行。
#[test]
fn plain_file_commands_still_run() {
    let env = Env::new();
    let results = env.run(
        &[],
        "",
        &["touch m1", "touch '$x'", "sed -i 's/[0-9]*/x/' a.txt", "sed -i.bak -e 's/$/!/' a.txt", "mkdir -p \"d e\"", "touch 'q*' && true", "touch m2 && python3 -c pass"],
    );
    // 串接的命令逐段判定（D-220，FR-153-36）
    let errors: Vec<_> = results.iter().map(|r| r.1).collect();
    assert_eq!(errors, [false, false, false, false, false, false, true], "{results:?}");
    for name in ["m1", "$x", "a.txt.bak", "d e", "q*"] {
        assert!(env.path("proj").join(name).exists(), "{name}");
    }
    assert!(!env.path("proj/m2").exists());
    assert_eq!(std::fs::read_to_string(env.path("proj/a.txt")).unwrap(), "xa1!\n");
}
