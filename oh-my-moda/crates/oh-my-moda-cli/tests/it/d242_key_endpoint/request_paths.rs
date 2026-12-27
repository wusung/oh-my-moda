//! L4：每一條會帶金鑰的請求路徑，在 AC-184-09 的環境都不送出 `ANTHROPIC_*`。
//!
//! 每條路徑跑兩次：只有 `ANTHROPIC_*` 時不送出任何帶金鑰的請求；另設 `MODA_API_KEY` 時確實送出請求、
//! 而且只帶 `<M>`。第二次同時證明該路徑真的會送請求，第一次的 0 個請求才有意義。

use crate::support::{count, Output, Sandbox, A, A_TOKEN, CALL_AGENT, CALL_BASH, FAIL_MAIN, IGNORED, M, SUB_PROMPT};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn anthropic_only() -> Sandbox {
    Sandbox::ommd_endpoint().with("ANTHROPIC_API_KEY", A).with("ANTHROPIC_AUTH_TOKEN", A_TOKEN)
}

#[track_caller]
fn check(name: &str, prepare: impl Fn(Sandbox) -> Sandbox, args: &[&str], stdin: &str) -> (Sandbox, Output) {
    eprintln!("路徑：{name}");
    let sb = prepare(anthropic_only());
    let o = sb.run_with_stdin(args, stdin);
    assert_eq!(sb.stub.keys(), Vec::<String>::new(), "{name} stderr: {}", o.stderr);
    assert_eq!(count(&o.stderr, IGNORED), 1, "{name} stderr: {}", o.stderr);
    sb.assert_absent(A, &o);
    sb.assert_absent(A_TOKEN, &o);

    let sb = prepare(anthropic_only().with("MODA_API_KEY", M));
    let o = sb.run_with_stdin(args, stdin);
    sb.assert_only_key(M, &o);
    assert_eq!(count(&o.stderr, IGNORED), 1, "{name} stderr: {}", o.stderr);
    sb.assert_absent(A, &o);
    sb.assert_absent(A_TOKEN, &o);
    sb.assert_not_printed(M, &o);
    (sb, o)
}

#[test]
fn single_request_commands() {
    let cases: [(&str, &[&str]); 6] = [
        ("-p", &["-p", "hi"]),
        ("--list-models", &["--list-models"]),
        ("--model 驗證", &["--model", "other", "-p", "hi"]),
        ("--file 下載", &["--file", "file_abc:out.txt", "-p", "hi"]),
        ("forward-subagent", &["forward-subagent", "--subagent-type", "general-purpose", "--prompt", "hi"]),
        ("agent-prompt（OpenAI 相容協定）", &["agent-prompt", "general-purpose", "hi"]),
    ];
    for (name, args) in cases {
        check(name, |sb| sb, args, "");
    }
}

#[test]
fn unset_model_listing() {
    check("未設定模型", |sb| sb.without("OMMD_MODEL"), &["-p", "hi"], "");
}

#[test]
fn interactive_model_listing() {
    let (sb, _) = check("互動 /model", |sb| sb, &["--interactive"], "/model\n/exit\n");
    assert!(sb.stub.requests().iter().any(|r| r.starts_with("GET ")), "{:?}", sb.stub.requests());
}

/// AC-184-10（子代理）。
#[test]
fn subagent() {
    let (sb, _) = check("子代理", |sb| sb, &["-p", CALL_AGENT], "");
    let from_subagent = |r: &String| r.contains(SUB_PROMPT) && !r.contains(CALL_AGENT);
    assert!(sb.stub.requests().iter().any(from_subagent), "子代理沒有送出請求");
}

#[test]
fn permission_classifier() {
    let (sb, _) = check("權限分類器", |sb| sb, &["--permission-mode", "auto", "-p", CALL_BASH], "");
    let classifier = |r: &String| r.contains("You are a permission classifier");
    assert!(sb.stub.requests().iter().any(classifier), "分類器沒有送出請求");
}

#[test]
fn fallback_model() {
    let (sb, o) = check("fallback", |sb| sb, &["--fallback-model", "other", "-p", FAIL_MAIN], "");
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    assert!(sb.stub.requests().iter().any(|r| r.contains(r#""model":"other""#)), "沒有切換到 fallback");
}

#[test]
fn goal_evaluator() {
    let args = ["--interactive", "--prompt-suggestions", "false"];
    let (sb, _) = check("/goal 評估", |sb| sb, &args, "/goal D242-CONDITION\n/exit\n");
    let posts = sb.stub.requests().iter().filter(|r| r.starts_with("POST ") && r.contains("D242-CONDITION")).count();
    assert!(posts >= 2, "應有主會話與評估器的請求：{posts}");
}

#[test]
fn auto_mode_critique() {
    let prepare = |sb: Sandbox| {
        sb.write("home/.ommd/settings.json", &serde_json::json!({"autoMode": {"allow": ["run tests"]}}));
        sb
    };
    check("auto-mode critique", prepare, &["auto-mode", "critique"], "");
}

fn git_repo(sb: Sandbox) -> Sandbox {
    let dir = sb.path("proj");
    let git = |args: &[&str]| {
        let status = Command::new("git").current_dir(&dir).args(args).status().unwrap();
        assert!(status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    for (key, value) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        git(&["config", key, value]);
    }
    for (branch, text) in [("main", "fn a() {}\n"), ("review", "fn a() { panic!() }\n")] {
        if branch != "main" {
            git(&["checkout", "-q", "-b", branch]);
        }
        std::fs::write(dir.join("a.rs"), text).unwrap();
        git(&["add", "a.rs"]);
        git(&["commit", "-q", "-m", branch]);
    }
    sb
}

#[test]
fn code_review() {
    check("ultrareview", git_repo, &["ultrareview"], "");
    check("-p /code-review", git_repo, &["-p", "/code-review"], "");
}

/// remote control：伺服器不會自行結束，因此另外驅動。
#[test]
fn remote_control() {
    for with_moda in [false, true] {
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let bind = format!("127.0.0.1:{port}");
        let mut sb = anthropic_only().with("OMMD_REMOTE_KEYS", "FAKE-D242-REMOTE").with("OMMD_REMOTE_BIND", &bind);
        if with_moda {
            sb = sb.with("MODA_API_KEY", M);
        }
        let stderr = std::fs::File::create(sb.path("server.err")).unwrap();
        let mut cmd = sb.command(&["--remote-control"]);
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(stderr);
        let _server = Kill(cmd.spawn().unwrap());
        let limit = Instant::now() + Duration::from_secs(60);
        let mut client = loop {
            match TcpStream::connect(&bind) {
                Ok(c) => break c,
                Err(e) => assert!(Instant::now() < limit, "伺服器沒有啟動：{e}"),
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        client.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        client.write_all(b"AUTH FAKE-D242-REMOTE\n").unwrap();
        let mut reader = BufReader::new(client.try_clone().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert!(line.starts_with("OK "), "{line}");
        client.write_all(b"hi\n").unwrap();
        // 有金鑰時等到請求；沒有金鑰時等到伺服器回報缺少金鑰（用戶端收得到或寫在 stderr）。
        let read_err = || std::fs::read_to_string(sb.path("server.err")).unwrap_or_default();
        while with_moda && sb.stub.hits() == 0 {
            assert!(Instant::now() < limit, "沒有送出請求：{}", read_err());
            std::thread::sleep(Duration::from_millis(50));
        }
        if !with_moda {
            std::thread::sleep(Duration::from_secs(2));
        }
        let o = Output { code: None, stdout: String::new(), stderr: read_err() };
        if with_moda {
            sb.assert_only_key(M, &o);
        } else {
            assert_eq!(sb.stub.keys(), Vec::<String>::new());
        }
        sb.assert_absent(A, &o);
        sb.assert_absent(A_TOKEN, &o);
    }
}

struct Kill(std::process::Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `setup-token`：只送出剛輸入的憑證；環境中的 `ANTHROPIC_*` 與它無關，也不提示。
#[test]
fn setup_token_validation() {
    let sb = anthropic_only();
    let o = sb.run_with_stdin(&["setup-token"], M);
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    sb.assert_only_key(M, &o);
    sb.assert_absent(A, &o);
    assert!(!o.stdout.contains(M) && !o.stderr.contains(M));
}
