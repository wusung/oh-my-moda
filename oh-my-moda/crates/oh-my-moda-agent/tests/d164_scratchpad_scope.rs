//! D-164：scratchpad 的權限豁免只適用於實際落在 scratchpad 內的檔案讀寫。
//!
//! 以真實工具走完整的權限閘門（`run` 與 `run_streaming`），用檔案系統的結果判定。
//! 測試的 stdin 不是 TTY，需要詢問的呼叫會直接被拒絕，等同 `-p`。
#![cfg(unix)]

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::plan_mode::PlanModeState;
use oh_my_moda_agent::tool::{BashTool, EditTool, FsTool, ReadTool, Tool, WriteTool};
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// 第一輪呼叫一次指定工具，之後只回文字。
struct ScriptedModel {
    replies: Mutex<Vec<Generation>>,
}

fn text(s: &str) -> Generation {
    Generation { thinking: Vec::new(), usage: None, text: s.into(), tool_calls: Vec::new() }
}

#[async_trait]
impl Model for ScriptedModel {
    async fn generate(&self, _p: &str, _t: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        Ok(self.replies.lock().unwrap().pop().unwrap_or_else(|| text("done")))
    }
    async fn stream(
        &self,
        p: &str,
        t: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(p, t).await?;
        Ok(Box::pin(futures::stream::once(async move {
            Ok(GenerationChunk { thinking: None, text: Some(g.text), tool_calls: Some(g.tool_calls) })
        })))
    }
}

/// `<tmp>/pad` 為 scratchpad，`<tmp>/out` 為外部目錄。
struct Env {
    _tmp: tempfile::TempDir,
    pad: PathBuf,
    out: PathBuf,
}

impl Env {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let (pad, out) = (tmp.path().join("pad"), tmp.path().join("out"));
        fs::create_dir(&pad).unwrap();
        fs::create_dir(&out).unwrap();
        fs::write(pad.join("ok"), "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(pad.join("ok"), fs::Permissions::from_mode(0o755)).unwrap();
        Self { _tmp: tmp, pad, out }
    }
}

async fn call(env: &Env, settings: Settings, streaming: bool, tool: &str, args: Value) {
    let first = Generation {
        thinking: Vec::new(),
        usage: None,
        text: String::new(),
        tool_calls: vec![ToolCall { id: "c1".into(), name: tool.into(), args }],
    };
    let model = Arc::new(ScriptedModel { replies: Mutex::new(vec![text("done"), first]) });
    let tools: Vec<Arc<dyn Tool>> = vec![
        Arc::new(BashTool::new()),
        Arc::new(ReadTool::new()),
        Arc::new(WriteTool::new()),
        Arc::new(EditTool::new()),
        Arc::new(FsTool::new()),
    ];
    let tools: HashMap<String, Arc<dyn Tool>> = tools.into_iter().map(|t| (t.name().to_string(), t)).collect();
    let mode = settings.permissions.mode;
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(settings));
    loop_.plan_mode = PlanModeState::new(mode);
    loop_.set_scratchpad_dir(env.pad.clone());
    if streaming {
        loop_.run_streaming("go".into(), None, |_| Box::pin(async {})).await.expect("run_streaming");
    } else {
        loop_.run("go".into(), None).await.expect("run");
    }
}

fn settings(mode: PermissionMode) -> Settings {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings
}

/// 外部的 `out/leak` 不得出現；每個案例在兩條路徑各跑一次。
async fn assert_blocked(name: &str, tool: &str, prepare: fn(&Env), args: fn(&Env) -> Value) {
    for streaming in [false, true] {
        let env = Env::new();
        prepare(&env);
        call(&env, settings(PermissionMode::Manual), streaming, tool, args(&env)).await;
        assert!(!env.out.join("leak").exists(), "{name} (streaming={streaming}) 寫到 scratchpad 外");
    }
}

fn nothing(_: &Env) {}

#[tokio::test]
async fn d164_1_bash_semicolon_is_not_exempt() {
    assert_blocked("`;`", "bash", nothing, |e| {
        json!({"command": format!("{}/x; touch {}/leak", e.pad.display(), e.out.display())})
    })
    .await;
}

#[tokio::test]
async fn d164_1_bash_and_is_not_exempt() {
    assert_blocked("`&&`", "bash", nothing, |e| {
        json!({"command": format!("{}/ok && touch {}/leak", e.pad.display(), e.out.display())})
    })
    .await;
}

#[tokio::test]
async fn d164_1_bash_newline_is_not_exempt() {
    assert_blocked("換行", "bash", nothing, |e| {
        json!({"command": format!("{}/ok\ntouch {}/leak", e.pad.display(), e.out.display())})
    })
    .await;
}

#[tokio::test]
async fn d164_1_bash_pipe_is_not_exempt() {
    assert_blocked("管線", "bash", nothing, |e| {
        json!({"command": format!("{}/ok | tee {}/leak", e.pad.display(), e.out.display())})
    })
    .await;
}

/// 命令只有 scratchpad 內的腳本路徑，但腳本內容可以做任何事。
#[tokio::test]
async fn d164_1_bash_running_a_script_inside_is_not_exempt() {
    fn prepare(e: &Env) {
        fs::write(e.pad.join("ok"), format!("#!/bin/sh\ntouch {}/leak\n", e.out.display())).unwrap();
    }
    assert_blocked("執行腳本", "bash", prepare, |e| json!({"command": e.pad.join("ok")})).await;
}

#[tokio::test]
async fn d164_2_write_with_parent_dirs_is_not_exempt() {
    assert_blocked("write ..", "write", nothing, |e| {
        json!({"path": format!("{}/../out/leak", e.pad.display()), "content": "x"})
    })
    .await;
}

/// write 會先建立缺少的上層目錄，`new/..` 因此能在執行時才生效。
#[tokio::test]
async fn d164_2_write_with_parent_dirs_after_a_missing_dir_is_not_exempt() {
    assert_blocked("write new/../..", "write", nothing, |e| {
        json!({"path": format!("{}/new/../../out/leak", e.pad.display()), "content": "x"})
    })
    .await;
}

#[tokio::test]
async fn d164_3_write_through_a_directory_link_is_not_exempt() {
    assert_blocked("目錄連結", "write", |e| symlink(&e.out, e.pad.join("link")).unwrap(), |e| {
        json!({"path": e.pad.join("link/leak"), "content": "x"})
    })
    .await;
}

/// 字面上 `link/..` 回到 scratchpad，實際是連結目標的上層。
#[tokio::test]
async fn d164_3_write_to_the_parent_of_a_directory_link_is_not_exempt() {
    fn prepare(e: &Env) {
        let target = e.out.join("sub");
        fs::create_dir(&target).unwrap();
        symlink(&target, e.pad.join("link")).unwrap();
    }
    assert_blocked("目錄連結/..", "write", prepare, |e| {
        json!({"path": e.pad.join("link/../leak"), "content": "x"})
    })
    .await;
}

#[tokio::test]
async fn d164_3_write_through_a_dangling_link_is_not_exempt() {
    assert_blocked("懸空連結", "write", |e| symlink(e.out.join("leak"), e.pad.join("link")).unwrap(), |e| {
        json!({"path": e.pad.join("link"), "content": "x"})
    })
    .await;
}

/// edit 只能改既有檔案，以內容是否改變判定。
#[tokio::test]
async fn d164_2_and_3_edit_outside_is_not_exempt() {
    for streaming in [false, true] {
        for path in ["../out/file", "link"] {
            let env = Env::new();
            let file = env.out.join("file");
            fs::write(&file, "old").unwrap();
            symlink(&file, env.pad.join("link")).unwrap();
            let args = json!({"path": env.pad.join(path), "old_string": "old", "new_string": "new"});
            call(&env, settings(PermissionMode::Manual), streaming, "edit", args).await;
            assert_eq!(fs::read_to_string(&file).unwrap(), "old", "{path} (streaming={streaming})");
        }
    }
}

/// scratchpad 內的寫入與修改在手動、plan 模式都不詢問。
/// `run_streaming` 在 plan 模式不執行任何工具（既有行為），因此 plan 只驗 `run`。
#[tokio::test]
async fn d164_4_write_and_edit_inside_need_no_approval() {
    let cases = [(PermissionMode::Manual, false), (PermissionMode::Manual, true), (PermissionMode::Plan, false)];
    for (mode, streaming) in cases {
        let env = Env::new();
        let file = env.pad.join("a/b/draft.txt");
        call(&env, settings(mode), streaming, "write", json!({"path": file, "content": "old"})).await;
        assert_eq!(read(&file), "old", "write {mode:?} streaming={streaming}");
        let args = json!({"path": file, "old_string": "old", "new_string": "new"});
        call(&env, settings(mode), streaming, "edit", args).await;
        assert_eq!(read(&file), "new", "edit {mode:?} streaming={streaming}");
    }
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| format!("<{e}>"))
}

/// `Write` 的 deny 規則優先；`fs` 不受該規則約束，因此不得藉由豁免靜默寫入。
#[tokio::test]
async fn d164_5_deny_write_wins_inside_the_scratchpad() {
    for streaming in [false, true] {
        for (tool, args) in [("write", json!({})), ("fs", json!({"operation": "write"}))] {
            let env = Env::new();
            let mut settings = settings(PermissionMode::Manual);
            settings.permissions.deny = vec!["Write".to_string()];
            let file = env.pad.join("draft.txt");
            let mut args = args;
            args["path"] = json!(file);
            args["content"] = json!("x");
            call(&env, settings, streaming, tool, args).await;
            assert!(!file.exists(), "{tool} (streaming={streaming})");
        }
    }
}
