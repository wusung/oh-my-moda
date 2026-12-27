//! D-248 測試共用：啟動背景工作階段，模型依腳本要求工具呼叫，並等到工作階段結束。

use crate::d114_support::{alive, Run};
use crate::d235_support::{read_request, response, tool_results, Call, Out, Repos};
use serde_json::Value;
use std::io::Write;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);
pub const STARTED: &str = "Background mode started";

#[derive(Default)]
struct Script {
    prefix: String,
    calls: std::iter::Enumerate<std::vec::IntoIter<Call>>,
    results: Vec<(bool, String)>,
    /// 帶有工具清單的模型請求數。
    requests: usize,
    /// 這些請求的 `max_tokens`。
    max_tokens: std::collections::BTreeSet<u64>,
}

/// `Repos` 加上自己的模型 stub；丟棄時結束尚未結束的背景行程。
pub struct Bg {
    pub repos: Repos,
    script: Arc<Mutex<Script>>,
    turns: usize,
}

impl std::ops::Deref for Bg {
    type Target = Repos;
    fn deref(&self) -> &Repos {
        &self.repos
    }
}

impl Bg {
    pub fn new() -> Self {
        let mut repos = Repos::new();
        let script = Arc::new(Mutex::new(Script::default()));
        let port = serve(Arc::clone(&script));
        repos.0.env("OMMD_BASE_URL", &format!("http://127.0.0.1:{port}"));
        let sessions = repos.path("sessions");
        repos.0.env("OMMD_SESSIONS_DIR", sessions.to_str().unwrap());
        // 只在暫存 HOME 內：工具呼叫不詢問。
        repos.write("home/.ommd/settings.json", r#"{"permissions":{"defaultMode":"bypassPermissions"}}"#);
        Self { repos, script, turns: 0 }
    }

    /// 之後的請求依序要求 `calls`；計數歸零。
    pub fn script(&mut self, calls: Vec<Call>) {
        self.turns += 1;
        *self.script.lock().unwrap() =
            Script { prefix: format!("toolu_d248_{}_", self.turns), calls: calls.into_iter().enumerate(), ..Script::default() };
    }

    pub fn model_requests(&self) -> usize {
        self.script.lock().unwrap().requests
    }

    /// 目前腳本中，各請求不重複的 `max_tokens`。
    pub fn max_tokens(&self) -> Vec<u64> {
        self.script.lock().unwrap().max_tokens.iter().copied().collect()
    }

    /// 目前腳本中各次工具呼叫的結果。
    pub fn results(&self, stderr: String) -> Out {
        Out { code: Some(0), results: self.script.lock().unwrap().results.clone(), offered: Vec::new(), stderr }
    }

    /// 在 `cwd` 執行 `ommd <args>` 到前景行程結束。
    #[track_caller]
    pub fn run_in(&mut self, cwd: &str, args: &[&str]) -> Run {
        self.repos.0.cwd(cwd);
        self.repos.run(args)
    }

    /// 在 `cwd` 執行 `ommd --background <args>`，等工作階段結束。
    #[track_caller]
    pub fn background_in(&mut self, cwd: &str, args: &[&str], calls: Vec<Call>) -> Finished {
        let known: Vec<Value> = self.records().iter().map(|r| r["id"].clone()).collect();
        self.script(calls);
        let run = self.run_in(cwd, &[&["--background"], args].concat());
        assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
        assert!(run.stdout.contains(STARTED), "{}", run.stdout);
        let new: Vec<Value> = self.records().into_iter().filter(|r| !known.contains(&r["id"])).collect();
        assert_eq!(new.len(), 1, "應該剛好多一筆紀錄：{new:#?}");
        self.finish(new[0]["short_id"].as_str().unwrap())
    }

    /// `ommd respawn <id>`，等重啟後的行程結束。
    #[track_caller]
    pub fn respawn(&mut self, id: &str, calls: Vec<Call>) -> Finished {
        self.script(calls);
        let run = self.run_in("proj", &["respawn", id]);
        assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
        self.finish(id)
    }

    #[track_caller]
    fn finish(&self, id: &str) -> Finished {
        let deadline = Instant::now() + LIMIT;
        let record = loop {
            let record = self.record(id);
            if record["exit_code"].is_number() {
                break record;
            }
            assert!(Instant::now() < deadline, "背景工作階段沒有結束：{record:#}\n{}", self.log(&record));
            std::thread::sleep(Duration::from_millis(30));
        };
        let stderr = self.log(&record);
        assert_eq!(record["exit_code"], 0, "{stderr}");
        let results = self.script.lock().unwrap().results.clone();
        Finished { id: id.into(), record, out: Out { code: Some(0), results, offered: Vec::new(), stderr } }
    }

    fn log(&self, record: &Value) -> String {
        record["log_path"].as_str().and_then(|path| std::fs::read_to_string(path).ok()).unwrap_or_default()
    }

    /// `proj` 登記的 worktree，不含起始的三筆。
    pub fn added(&self) -> Vec<String> {
        self.worktrees("proj").split_off(3)
    }
}

impl Drop for Bg {
    fn drop(&mut self) {
        let unfinished = || self.repos.records().into_iter().filter(|r| r["exit_code"].is_null());
        // 剛啟動的紀錄還沒有行程資料，稍等它寫入，才不會留下行程。
        let deadline = Instant::now() + Duration::from_secs(5);
        while unfinished().any(|r| r["pgid"].is_null()) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(30));
        }
        for record in unfinished() {
            let (Some(pgid), Some(pid)) = (record["pgid"].as_i64(), record["pid"].as_i64()) else { continue };
            // SAFETY: 只對本測試建立、尚未結束的背景行程群組送訊號。
            unsafe { libc::killpg(pgid as i32, libc::SIGKILL) };
            // 監督行程不是測試的子行程，由 init 回收；等它消失。
            while alive(pid) && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(30));
            }
        }
    }
}

/// 已結束的背景工作階段。
pub struct Finished {
    pub id: String,
    pub record: Value,
    pub out: Out,
}

impl Finished {
    pub fn conversation(&self) -> String {
        self.record["conversation_id"].as_str().expect("conversation_id").to_string()
    }
}

/// 啟動 127.0.0.1 的 stub，回傳 port。
fn serve(script: Arc<Mutex<Script>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let Some(request) = read_request(&mut stream) else {
                let _ = stream.write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                continue;
            };
            let mut script = script.lock().unwrap();
            let with_tools = request["tools"].as_array().is_some_and(|t| !t.is_empty());
            let call = if with_tools {
                script.requests += 1;
                script.max_tokens.extend(request["max_tokens"].as_u64());
                script.results = tool_results(&request, &script.prefix);
                script.calls.next()
            } else {
                None
            };
            let _ = stream.write_all(&response(call, &script.prefix, "done"));
        }
    });
    port
}
