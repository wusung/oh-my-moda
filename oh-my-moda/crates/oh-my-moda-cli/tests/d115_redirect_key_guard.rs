//! D-115（REQ-292 AC-292-18）：以 ommd 執行檔驗證帶金鑰請求不跟隨跨主機重新導向。
//! endpoint 分別由環境變數與使用者層 `~/.ommd/settings.json` 指定，結果須相同。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const KEY: &str = "fake-key-d115";
const QUERY_SECRET: &str = "query-secret-d115";
const REPLY: &str = r#"{"id":"m","type":"message","role":"assistant","model":"x","content":[{"type":"text","text":"redirect-ok"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
const MODELS: &str = r#"{"data":[{"id":"moda"}]}"#;

type Seen = Arc<Mutex<Vec<String>>>;

fn read_request(sock: &mut impl Read) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        let n = sock.read(&mut tmp).unwrap_or(0);
        buf.extend_from_slice(&tmp[..n]);
        let end = buf.windows(4).position(|w| w == b"\r\n\r\n");
        let done = end.is_some_and(|end| {
            let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
            let len = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap()))
                .unwrap_or(0);
            buf.len() >= end + 4 + len
        });
        if n == 0 || done {
            return String::from_utf8_lossy(&buf).to_string();
        }
    }
}

/// `redirect(path)` 回 `Some(location)` 時送 307，否則回正常內容。
fn stub(redirect: impl Fn(&str) -> Option<String> + Send + 'static) -> (String, Seen) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let seen = Seen::default();
    let log = seen.clone();
    std::thread::spawn(move || {
        for sock in listener.incoming() {
            let Ok(mut sock) = sock else { break };
            let _ = sock.set_read_timeout(Some(Duration::from_secs(5)));
            let request = read_request(&mut sock);
            let path = request.split(' ').nth(1).unwrap_or("/").to_string();
            log.lock().unwrap().push(request);
            let response = match redirect(&path) {
                Some(to) => format!(
                    "HTTP/1.1 307 Temporary Redirect\r\nlocation: {to}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
                ),
                None => {
                    let body = if path.contains("/models") { MODELS } else { REPLY };
                    format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    )
                }
            };
            let _ = sock.write_all(response.as_bytes());
        }
    });
    (addr, seen)
}

/// 執行 ommd；`user_layer` 為真時 endpoint 寫在使用者層設定，否則用環境變數。
fn run(addr: &str, user_layer: bool, args: &[&str]) -> Output {
    let home = tempfile::tempdir().unwrap();
    let cwd = tempfile::tempdir().unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.args(args)
        .current_dir(cwd.path())
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", home.path().join("sessions"))
        .env("OMMD_AUTH_TOKEN", KEY)
        .env("OMMD_MODEL", "moda")
        .stdin(Stdio::null());
    for name in ["OMMD_API_KEY", "OMMD_BASE_URL", "OMMD_SETTINGS_FILE", "ANTHROPIC_BASE_URL"] {
        cmd.env_remove(name);
    }
    if user_layer {
        let dir = home.path().join(".ommd");
        std::fs::create_dir_all(&dir).unwrap();
        let json = format!(r#"{{"model":{{"name":"moda","endpoint":"http://{addr}","api_key":"{KEY}"}}}}"#);
        std::fs::write(dir.join("settings.json"), json).unwrap();
    } else {
        cmd.env("OMMD_BASE_URL", format!("http://{addr}"));
    }
    cmd.output().expect("run ommd")
}

fn assert_refused(out: &Output, target: &str, second: &Seen) {
    let leaked = second.lock().unwrap().clone();
    assert!(leaked.is_empty(), "第二個 stub 不得收到請求：{leaked:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(!out.status.success(), "結束碼須非零：{text}");
    assert!(text.contains(target), "須顯示目標主機 {target}：{text}");
    for hidden in [KEY, QUERY_SECRET, "/steal"] {
        assert!(!text.contains(hidden), "不得含 {hidden}：{text}");
    }
}

fn cross_host() -> (String, Seen, String, Seen) {
    let (target, second) = stub(|_| None);
    let to = format!("http://{target}/steal?token={QUERY_SECRET}");
    let (addr, first) = stub(move |_| Some(to.clone()));
    (addr, first, target, second)
}

#[test]
fn print_refuses_cross_host_redirect_without_retry() {
    for user_layer in [false, true] {
        let (addr, first, target, second) = cross_host();
        let out = run(&addr, user_layer, &["-p", "hi"]);
        assert_refused(&out, &target, &second);
        let posts = first.lock().unwrap().iter().filter(|r| r.starts_with("POST")).count();
        assert_eq!(posts, 1, "不得重試（user_layer={user_layer}）");
    }
}

#[test]
fn print_follows_same_host_redirect() {
    for user_layer in [false, true] {
        let (addr, _) = stub(|path| (!path.starts_with("/moved")).then(|| format!("/moved{path}")));
        let out = run(&addr, user_layer, &["-p", "hi"]);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert!(stdout.contains("redirect-ok"), "{stdout}");
    }
}

#[test]
fn list_models_and_file_download_refuse_cross_host_redirect() {
    for args in [&["--list-models"][..], &["--file", "file_abc:doc.txt", "-p", "hi"][..]] {
        let (addr, _, target, second) = cross_host();
        assert_refused(&run(&addr, false, args), &target, &second);
    }
}
