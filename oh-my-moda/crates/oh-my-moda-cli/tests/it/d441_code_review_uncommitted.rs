//! D-441（REQ-276 FR-276-03、08）：`/code-review` 納入未提交的已追蹤改動。
//!
//! 模型為 127.0.0.1 的 stub：回報審查請求 diff 中含 `BUG` 的新增行。`gh` 為 PATH 上的假執行檔。
#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

/// 收到的審查請求內容與 `--fix` 回覆的 patch。
#[derive(Default)]
struct Model {
    reviews: Vec<String>,
    patch: String,
}

/// diff 中含 `BUG` 的新增行。
fn findings(prompt: &str) -> Vec<Value> {
    let diff = prompt.split("<diff>\n").nth(1).unwrap_or("");
    let (mut file, mut line, mut out) = (String::new(), 0usize, Vec::new());
    for l in diff.lines() {
        if let Some(name) = l.strip_prefix("+++ ") {
            file = name.trim_start_matches("b/").to_string();
        } else if let Some(hunk) = l.strip_prefix("@@ -") {
            let plus = hunk.split(" +").nth(1).unwrap_or("1");
            line = plus.split([',', ' ']).next().and_then(|n| n.parse().ok()).unwrap_or(1);
        } else if let Some(added) = l.strip_prefix('+') {
            if added.contains("BUG") {
                out.push(json!({"file": file, "line": line, "summary": added.trim(), "suggestion": "fix"}));
            }
            line += 1;
        } else if l.starts_with(' ') {
            line += 1;
        }
    }
    out
}

fn serve(model: &Mutex<Model>, mut stream: TcpStream) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let (mut length, mut line) = (0, String::new());
    while reader.read_line(&mut line).is_ok_and(|n| n > 0) && line != "\r\n" {
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = v.trim().parse().unwrap_or(0);
        }
        line.clear();
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok();
    let request: Value = serde_json::from_slice(&body).unwrap_or_default();
    let content = &request["messages"][0]["content"];
    let prompt = content.as_str().map(str::to_string).unwrap_or_else(|| content[0]["text"].as_str().unwrap_or("").to_string());
    let mut model = model.lock().unwrap();
    let text = if prompt.starts_with("You are a code fixing subagent") {
        format!("```diff\n{}```", model.patch)
    } else {
        model.reviews.push(prompt.clone());
        Value::Array(findings(&prompt)).to_string()
    };
    let reply = json!({"id": "m", "type": "message", "role": "assistant", "model": "moda",
        "content": [{"type": "text", "text": text}], "stop_reason": "end_turn",
        "usage": {"input_tokens": 1, "output_tokens": 1}})
    .to_string();
    let _ = write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}", reply.len());
}

struct Fixture {
    root: tempfile::TempDir,
    port: u16,
    model: Arc<Mutex<Model>>,
}

impl Fixture {
    /// main 上一個 commit：`a.rs`、`b.rs`。
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for dir in ["home", "work", "bin"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let model = Arc::new(Mutex::new(Model::default()));
        let shared = Arc::clone(&model);
        std::thread::spawn(move || listener.incoming().flatten().for_each(|s| serve(&shared, s)));
        let fx = Self { root, port, model };
        fx.git(&["init", "-q", "-b", "main"]);
        for (key, value) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
            fx.git(&["config", key, value]);
        }
        fx.commit("a.rs", "fn a() {}\n");
        fx.commit("b.rs", "fn b() {}\n");
        fx
    }

    fn work(&self, name: &str) -> PathBuf {
        self.root.path().join("work").join(name)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.work(name), text).unwrap();
    }

    fn git(&self, args: &[&str]) {
        let ok = Command::new("git").current_dir(self.root.path().join("work")).args(args).status().unwrap().success();
        assert!(ok, "git {args:?}");
    }

    fn commit(&self, name: &str, text: &str) {
        self.write(name, text);
        self.git(&["add", name]);
        self.git(&["commit", "-q", "-m", name]);
    }

    fn command(&self, args: &[&str]) -> Command {
        let home = self.root.path().join("home");
        let path = format!("{}:{}", self.root.path().join("bin").display(), std::env::var("PATH").unwrap());
        let mut command = Command::new(env!("CARGO_BIN_EXE_ommd"));
        command.args(args).current_dir(self.root.path().join("work")).env("PATH", path);
        command.env("HOME", &home).env("OMMD_SESSIONS_DIR", home.join("sessions"));
        command.env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port)).env("OMMD_MODEL", "moda");
        command.env("OMMD_AUTH_TOKEN", "test-fake-token").env("NO_COLOR", "1");
        command.env_remove("OMMD_API_KEY").env_remove("MODA_API_KEY").env_remove("OMMD_SETTINGS_FILE");
        command.stdin(Stdio::null());
        command
    }

    fn review(&self, command: &str) -> Output {
        self.command(&["-p", command]).output().unwrap()
    }

    /// 審查成功的輸出。
    fn output(&self, command: &str) -> String {
        let out = self.review(command);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// 取出目前收到的審查請求。
    fn requests(&self) -> String {
        std::mem::take(&mut self.model.lock().unwrap().reviews).join("\n")
    }

    /// 假 `gh`：`pr diff` 印 `diff`；每次呼叫的參數記在 `gh.log`。`fail` 是讓第 1 次 `api` 失敗。
    fn fake_gh(&self, diff: &str, fail: bool) {
        let root = self.root.path();
        std::fs::write(root.join("pr.diff"), diff).unwrap();
        let failing = if fail { format!("[ -e '{0}/failed' ] || {{ touch '{0}/failed'; echo boom >&2; exit 1; }}; ", root.display()) } else { String::new() };
        let script = format!(
            "#!/bin/sh\nprintf '%s ' \"$@\" | tr '\\n' ' ' >> '{0}/gh.log'\nprintf '\\n' >> '{0}/gh.log'\ncase \"$1 $2\" in\n\
             'pr diff') cat '{0}/pr.diff';;\n'pr view') case \"$*\" in *number*) echo 7;; *) echo deadbeef;; esac;;\n\
             'api --method') {failing}echo '{{}}';;\n*) echo '{{}}';;\nesac\n",
            root.display()
        );
        let gh = root.join("bin/gh");
        std::fs::write(&gh, script).unwrap();
        std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn posts(&self) -> Vec<String> {
        let log = std::fs::read_to_string(self.root.path().join("gh.log")).unwrap_or_default();
        log.lines().filter(|l| l.starts_with("api ")).map(str::to_string).collect()
    }
}

#[test]
fn d441_uncommitted_change_on_main_is_reviewed() {
    let fx = Fixture::new();
    fx.write("a.rs", "fn a() {} // BUG dirty\n");
    let out = fx.output("/code-review");
    assert!(out.contains("BUG dirty") && fx.requests().contains("BUG dirty"), "{out}");
    fx.git(&["checkout", "--", "a.rs"]);
    let out = fx.output("/code-review");
    let sent = fx.requests();
    assert!(!sent.is_empty() && !sent.contains("BUG dirty"), "{sent}");
    assert!(out.contains("沒有可審查的改動") && !out.contains("found no issues"), "{out}");
}

#[test]
fn d441_staged_file_is_reviewed_and_untracked_is_only_counted() {
    let fx = Fixture::new();
    fx.write("new.rs", "fn n() {} // BUG fresh\n");
    let out = fx.output("/code-review");
    let sent = fx.requests();
    assert!(!sent.is_empty() && !sent.contains("BUG fresh") && !sent.contains("new.rs"), "{sent}");
    assert!(out.contains("1 個未追蹤檔") && out.contains("git add") && !out.contains("found no issues"), "{out}");
    fx.git(&["add", "new.rs"]);
    fx.output("/code-review");
    assert!(fx.requests().contains("BUG fresh"));
}

#[test]
fn d441_feature_branch_has_committed_and_uncommitted() {
    let fx = Fixture::new();
    fx.git(&["checkout", "-q", "-b", "feature"]);
    fx.commit("a.rs", "fn a() {} // BUG committed\n");
    fx.output("/code-review");
    let sent = fx.requests();
    assert!(sent.contains("BUG committed") && !sent.contains("BUG dirty"), "{sent}");
    fx.write("b.rs", "fn b() {} // BUG dirty\n");
    fx.output("/code-review");
    let sent = fx.requests();
    assert!(sent.contains("BUG committed") && sent.contains("BUG dirty"), "{sent}");
}

#[test]
fn d441_path_target_and_detached_head_include_uncommitted() {
    let fx = Fixture::new();
    fx.git(&["checkout", "-q", "--detach"]);
    fx.output("/code-review a.rs");
    assert!(!fx.requests().contains("BUG dirty"));
    fx.write("a.rs", "fn a() {} // BUG dirty\n");
    for command in ["/code-review a.rs", "/code-review"] {
        fx.output(command);
        assert!(fx.requests().contains("BUG dirty"), "{command}");
    }
}

#[test]
fn d441_textconv_does_not_run() {
    let fx = Fixture::new();
    let marker = fx.root.path().join("ran");
    fx.commit(".gitattributes", "*.rs diff=mark\n");
    fx.git(&["config", "diff.mark.textconv", &format!("sh -c 'touch {}; cat \"$0\"'", marker.display())]);
    fx.write("a.rs", "fn a() {} // BUG dirty\n");
    let trusted = fx.command(&["-p", "/code-review"]).env("OMMD_TRUST_WORKSPACE", "1").output().unwrap();
    assert!(trusted.status.success(), "{}", String::from_utf8_lossy(&trusted.stderr));
    assert!(fx.requests().contains("BUG dirty"));
    assert!(!marker.exists(), "textconv 被執行");
    fx.git(&["diff"]);
    assert!(marker.exists(), "對照：直接 git diff 會執行");
}

#[test]
fn d441_untrusted_filter_fails_the_command() {
    let fx = Fixture::new();
    let marker = fx.root.path().join("ran");
    fx.commit(".gitattributes", "*.rs filter=mark\n");
    fx.write("a.rs", "fn a() {} // BUG dirty\n");
    fx.git(&["config", "filter.mark.clean", &format!("sh -c 'touch {}; cat'", marker.display())]);
    let out = fx.review("/code-review");
    assert!(!out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
    assert!(!marker.exists() && fx.requests().is_empty());
    fx.git(&["config", "--unset", "filter.mark.clean"]);
    assert!(fx.output("/code-review").contains("BUG dirty"));
}

#[test]
fn d441_fix_changes_the_uncommitted_bug() {
    let good = "--- a/a.rs\n+++ b/a.rs\n@@ -1 +1 @@\n-fn a() {} // BUG dirty\n+fn a() {}\n";
    let bad = "--- a/a.rs\n+++ b/a.rs\n@@ -1 +1 @@\n-no such line\n+fn a() {}\n";
    for (patch, expected) in [(good, "fn a() {}\n"), (bad, "fn a() {} // BUG dirty\n")] {
        let fx = Fixture::new();
        fx.write("a.rs", "fn a() {} // BUG dirty\n");
        fx.model.lock().unwrap().patch = patch.to_string();
        fx.review("/code-review --fix");
        assert_eq!(std::fs::read_to_string(fx.work("a.rs")).unwrap(), expected);
    }
}

/// `a.rs`、`b.rs` 已提交 bug；回傳只含 `a.rs` 與 `b.rs` 的 PR diff。
fn pull_request() -> (Fixture, &'static str) {
    let fx = Fixture::new();
    fx.git(&["checkout", "-q", "-b", "feature"]);
    fx.commit("a.rs", "fn a() {} // BUG first\n");
    fx.commit("b.rs", "fn b() {} // BUG second\n");
    fx.commit("c.rs", "fn c() {} // BUG outside\n");
    let diff = "diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -1 +1 @@\n-fn a() {}\n+fn a() {} // BUG first\n\
                diff --git a/b.rs b/b.rs\n--- a/b.rs\n+++ b/b.rs\n@@ -1 +1 @@\n-fn b() {}\n+fn b() {} // BUG second\n";
    (fx, diff)
}

/// 有未提交改動的檔案與不在 PR diff 內的 finding 只印在終端。
#[test]
fn d441_comment_posts_only_what_the_pull_request_contains() {
    let (fx, diff) = pull_request();
    fx.fake_gh(diff, false);
    fx.write("b.rs", "fn b() {} // BUG second\nfn d() {} // BUG secret\n");
    let out = fx.output("/code-review --comment");
    let posts = fx.posts();
    assert_eq!(posts.len(), 1, "{posts:?}\n{out}");
    assert!(posts[0].contains("path=a.rs") && !posts[0].contains("secret"), "{posts:?}");
    assert!(out.contains("該檔有未提交改動") && out.contains("不在 PR diff 內"), "{out}");
}

#[test]
fn d441_comment_continues_after_a_failed_post() {
    let (fx, diff) = pull_request();
    fx.fake_gh(diff, true);
    let out = fx.output("/code-review --comment");
    assert_eq!(fx.posts().len(), 2, "{out}");
    assert!(out.contains("posted 1 comment(s)") && out.contains("發布失敗 1 則"), "{out}");
}
