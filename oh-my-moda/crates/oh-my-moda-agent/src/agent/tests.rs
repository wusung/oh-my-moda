use super::*;
use oh_my_moda_config::output_style::{OutputStyle, OutputStyleSource};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, Model};
use std::pin::Pin;
use tempfile::TempDir;

/// Isolate HOME so a developer's real ~/.claude/AGENTS.md never leaks into
/// these tests (REQ-008 injection happens at Agent::new time). The `TempDir` is
/// held by the caller until the test function ends, then auto-`remove_dir_all`s.
pub(crate) static HOME_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(crate) fn isolated_home() -> TempDir {
    tempfile::Builder::new()
        .prefix("ommd-agent-test-home-")
        .tempdir()
        .expect("create isolated home")
}

pub(crate) fn set_home(dir: &std::path::Path) {
    // SAFETY: tests hold HOME_LOCK; the value is identical across calls.
    unsafe { std::env::set_var("HOME", dir) };
}

struct CapturingModel {
    prompts: Arc<std::sync::Mutex<Vec<String>>>,
}

#[async_trait::async_trait]
impl Model for CapturingModel {
    async fn generate(
        &self,
        prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<Generation, anyhow::Error> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        Ok(Generation {
            thinking: Vec::new(), usage: None,
            text: "OK".to_string(),
            tool_calls: Vec::new(),
        })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<
        Pin<Box<dyn futures::Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        unimplemented!()
    }
}

#[tokio::test]
async fn agent_run_sends_system_prompt_as_first_message() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let model = Arc::new(CapturingModel { prompts: prompts.clone() });
    let settings = Arc::new(Settings::default());
    let mut agent = Agent::new(model, settings);
    agent.set_default_agent_type(Some("default".to_string()));
    agent.system_prompt_append = Some("You only reply in uppercase.".to_string());

    let result = agent.run("Hello".to_string(), None).await;
    assert!(result.is_ok());

    let captured = prompts.lock().unwrap();
    assert_eq!(captured.len(), 1);
    let payload: serde_json::Value =
        serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
    let msgs = payload.as_array().expect("messages must be an array");
    assert_eq!(msgs[0]["role"], "system");
    let sys = msgs[0]["content"].as_str().unwrap();
    // SA-035 FR-035-06／AC-035-20：主會話代理不加「You are running as agent type」前綴。
    assert!(!sys.contains("You are running as agent type"));
    assert!(sys.contains("You only reply in uppercase"));
    assert_eq!(msgs[1]["role"], "user");
    assert_eq!(msgs[1]["content"], "Hello");
}

#[tokio::test]
async fn agent_run_without_system_prompt_sends_no_system_message() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let model = Arc::new(CapturingModel { prompts: prompts.clone() });
    let settings = Arc::new(Settings::default());
    let agent = Agent::new(model, settings);

    let result = agent.run("Hello".to_string(), None).await;
    assert!(result.is_ok());

    let captured = prompts.lock().unwrap();
// Expect one captured prompt (which is a JSON array of two messages: system and user)
    assert_eq!(captured.len(), 1);
    let payload: serde_json::Value =
        serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
    let msgs = payload.as_array().expect("messages must be an array");
    // First message should be the system prompt with the REQ-237 core system prompt as its base.
    assert_eq!(msgs[0]["role"], "system");
    let sys_content = msgs[0]["content"].as_str().unwrap();
    assert!(sys_content.contains("ommd"));
    assert!(sys_content.contains("concise"));
    assert!(sys_content.contains("confirmation"));
    // Second message should be user input
    assert_eq!(msgs[1]["role"], "user");
    assert_eq!(msgs[1]["content"], "Hello");
    // Ensure no additional system messages beyond the first one
    let system_count = msgs.iter().filter(|m| m["role"] == "system").count();
    assert_eq!(system_count, 1);
}

#[tokio::test]
async fn output_style_seeded_from_settings() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let model = Arc::new(CapturingModel { prompts: prompts.clone() });
    let mut settings = Settings::default();
    settings.output_style = Some("Concise".to_string());
    let mut agent = Agent::new(model, Arc::new(settings));
    agent.set_default_agent_type(Some("default".to_string()));
    let result = agent.run("Hello".to_string(), None).await;
    assert!(result.is_ok());

    let captured = prompts.lock().unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
    let msgs = payload.as_array().expect("messages must be an array");
    let sys = msgs[0]["content"].as_str().unwrap();
    assert!(sys.contains("Be concise."), "settings.outputStyle 選中的風格內容應注入系統提示");
}

#[tokio::test]
async fn output_style_settings_wrong_case_falls_back_to_default() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let model = Arc::new(CapturingModel { prompts: prompts.clone() });
    let mut settings = Settings::default();
    // 小寫 "explanatory" 與內建 "Explanatory" 大小寫不同：設定值比對大小寫敏感，須退回 Default。
    settings.output_style = Some("explanatory".to_string());
    let mut agent = Agent::new(model, Arc::new(settings));
    agent.set_default_agent_type(Some("default".to_string()));
    let result = agent.run("Hello".to_string(), None).await;
    assert!(result.is_ok());

    let captured = prompts.lock().unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
    let msgs = payload.as_array().expect("messages must be an array");
    let sys = msgs[0]["content"].as_str().unwrap();
    assert!(!sys.contains("Insight"), "拼錯（大小寫不符）的 Explanatory 不得套用");
    assert!(sys.contains("You are ommd"), "退回 Default 後仍含內建 core system prompt");
}

#[test]
fn custom_style_keep_coding_instructions_false_omits_builtin_swe_instructions() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let model = Arc::new(CapturingModel { prompts: Arc::new(std::sync::Mutex::new(Vec::new())) });
    let mut agent = Agent::new(model, Arc::new(Settings::default()));
    agent.output_styles.insert(OutputStyle {
        name: "Custom".to_string(),
        description: None,
        content: "Be custom.".to_string(),
        keep_coding_instructions: false, // 預設
        force_for_plugin: false,
        source: OutputStyleSource::Project,
    });
    agent.output_styles.set_selected(Some("Custom".to_string()));

    let parts = agent.system_prompt_text(&Scratchpad::default(), None).unwrap();
    assert!(!parts.contains("You are ommd"), "keep-coding-instructions=false 時移除內建 SWE 指令");
    assert!(parts.contains("Output style (Custom):"), "自訂風格內容仍注入系統提示");

    // keep-coding-instructions: true 時保留內建 SWE 指令。
    agent.output_styles.insert(OutputStyle {
        name: "Custom".to_string(),
        description: None,
        content: "Be custom.".to_string(),
        keep_coding_instructions: true,
        force_for_plugin: false,
        source: OutputStyleSource::Project,
    });
    let parts = agent.system_prompt_text(&Scratchpad::default(), None).unwrap();
    assert!(parts.contains("You are ommd"), "keep-coding-instructions=true 時保留內建 SWE 指令");
    assert!(parts.contains("Output style (Custom):"), "自訂風格內容仍注入系統提示");
}

#[tokio::test]
async fn system_prompt_has_base_prompt_with_append_after_it() {
    // AC-202-03：未給 --append-system-prompt 時 system 訊息非空且含 base prompt；
    // AC-202-03／04：給 append 時 base prompt 與 append 皆在系統訊息中，append 位於
    // base prompt 之後（疊加不覆寫，AGENTS.md 位於兩者之間，見 system_prompt_parts 順序）。
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let model = Arc::new(CapturingModel { prompts: prompts.clone() });
    let settings = Arc::new(Settings::default());
    let mut agent = Agent::new(model, settings);
    agent.set_default_agent_type(Some("default".to_string()));
    agent.system_prompt_append = Some("APPEND_MARKER_XYZ".to_string());
    let result = agent.run("Hello".to_string(), None).await;
    assert!(result.is_ok(), "agent.run 必須成功：{result:?}");
    let captured = prompts.lock().unwrap();
    assert_eq!(captured.len(), 1, "應只捕獲一次模型請求");
    let payload: serde_json::Value =
        serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
    let msgs = payload.as_array().expect("messages must be an array");
    assert_eq!(msgs[0]["role"], "system");
    let sys = msgs[0]["content"].as_str().unwrap();
    assert!(!sys.is_empty(), "base prompt 不得為空");
    assert!(sys.contains("You are ommd"), "系統訊息必須含 base prompt");
    let base_idx = sys.find("You are ommd").expect("base prompt 缺失");
    let append_idx = sys.find("APPEND_MARKER_XYZ").expect("append 缺失");
    assert!(base_idx < append_idx, "append 必須疊加在 base prompt 之後");
}

#[tokio::test]
async fn system_prompt_sent_to_model_contains_environment_block() {
    // SA-249／REQ-238 AC-238-01～03：送出給模型的 system 訊息必須含環境段落
    //（cwd 絕對路徑、platform 含架構、當日日期），且位於 base prompt 之後。
    // 其他測試會並行 set_current_dir，故不比對確切 cwd，只驗證為絕對路徑。
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let model = Arc::new(CapturingModel { prompts: prompts.clone() });
    let agent = Agent::new(model, Arc::new(Settings::default()));
    let result = agent.run("Hello".to_string(), None).await;
    assert!(result.is_ok(), "agent.run 必須成功：{result:?}");
    let captured = prompts.lock().unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
    let sys = payload[0]["content"].as_str().expect("system content");
    assert_eq!(payload[0]["role"], "system");
    let env_idx = sys.find("## Environment").expect("環境段落缺失");
    let base_idx = sys.find("You are ommd").expect("base prompt 缺失");
    assert!(base_idx < env_idx, "環境段落必須位於 base prompt 之後");
    let cwd_line = sys.lines().find(|l| l.starts_with("- cwd: ")).expect("cwd 缺失");
    let cwd = cwd_line.trim_start_matches("- cwd: ");
    assert!(std::path::Path::new(cwd).is_absolute(), "cwd 必須為絕對路徑：{cwd}");
    let platform = sys.lines().find(|l| l.starts_with("- platform: ")).expect("platform 缺失");
    assert!(platform.contains(std::env::consts::ARCH), "platform 必須含架構：{platform}");
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    assert!(sys.contains(&format!("- date: {today}")), "date 必須為當日 {today}");
}

#[test]
fn main_agent_system_prompt_without_subagent_suffix() {
    // D-085：主代理（default_agent_type 未設，回退 "default"）的 system prompt
    // 不得附加 SUBAGENT_SUFFIX（" You are a subagent…"）。
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let agent = Agent::new(
        Arc::new(CapturingModel {
            prompts: Arc::new(std::sync::Mutex::new(Vec::new())),
        }),
        Arc::new(Settings::default()),
    );
    let parts = agent
        .system_prompt_text(&Scratchpad::default(), None)
        .expect("主代理 system prompt 不得為空");
    assert!(
        !parts.contains("You are a subagent"),
        "主代理 system prompt 不得含子代理後綴：{parts}"
    );
}

#[test]
fn subagent_system_prompt_contains_subagent_suffix() {
    // D-085：以子代理身份執行（is_subagent = true）時，system prompt 須疊加
    // SUBAGENT_SUFFIX。
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let mut agent = Agent::new(
        Arc::new(CapturingModel {
            prompts: Arc::new(std::sync::Mutex::new(Vec::new())),
        }),
        Arc::new(Settings::default()),
    );
    agent.is_subagent = true;
    agent.set_default_agent_type(Some("code-review".to_string()));
    let parts = agent
        .system_prompt_text(&Scratchpad::default(), None)
        .expect("子代理 system prompt 不得為空");
    assert!(
        parts.contains("You are a subagent"),
        "子代理 system prompt 應含子代理後綴：{parts}"
    );
    assert!(parts.contains("You are running as agent type 'code-review'"));
}

/// 名稱對照曾誤寫成 `exitreeworktree`，指定工具清單時得不到 `ExitWorktreeTool`（D-249）。
#[test]
fn worktree_tools_are_found_by_name() {
    let settings = Arc::new(Settings::default());
    let find = |name: &str| {
        let manager = Arc::new(crate::subagent::SubagentManager::new(Settings::default()));
        let plan_mode = crate::plan_mode::PlanModeState::new(settings.permissions.mode);
        get_tools_by_names(&[name.to_string()], manager, Arc::clone(&settings), &plan_mode).iter().map(|t| t.name()).collect::<Vec<_>>()
    };
    assert_eq!(find("EnterWorktree"), ["EnterWorktreeTool"]);
    assert_eq!(find("ExitWorktree"), ["ExitWorktreeTool"]);
    assert_eq!(find("ExitWorktreeTool"), ["ExitWorktreeTool"]);
    assert!(find("exitreeworktree").is_empty());
}

/// FR-021-07：裸模式內建工具上限為 Bash、Edit、Read（AC-021-05）。
#[test]
fn bare_keeps_only_bash_edit_read() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let model = Arc::new(CapturingModel { prompts: Arc::new(std::sync::Mutex::new(Vec::new())) });
    let mut agent = Agent::new(model, Arc::new(Settings::default())).with_bare(true);
    let names: std::collections::BTreeSet<String> = agent.tools.keys().cloned().collect();
    assert_eq!(names, ["bash".to_string(), "edit".to_string(), "read".to_string()].into(), "裸模式僅保留 Bash/Edit/Read，實際: {names:?}");
}

/// FR-021-04：裸模式不載入自動探索的 CLAUDE.md／AGENTS.md（AC-021-04 部分）。
#[test]
fn bare_clears_claude_md() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let model = Arc::new(CapturingModel { prompts: Arc::new(std::sync::Mutex::new(Vec::new())) });
    let mut agent = Agent::new(model, Arc::new(Settings::default()));
    crate::agent::system_prompt_parts::write_claude_md(&agent.claude_md, Some("MARK-CLAUDEMD".to_string()));
    let agent = agent.with_bare(true);
    assert!(crate::agent::system_prompt_parts::read_claude_md(&agent.claude_md).is_none(), "裸模式應清空自動探索的 CLAUDE.md");
}

/// FR-021-10／AC-021-10：裸模式 Bash 拒絕 run_in_background。
#[test]
fn bare_bash_rejects_run_in_background() {
    let tool = crate::tool::bash::BashTool::new().with_bare();
    let rt = tokio::runtime::Runtime::new().unwrap();
    let err = rt.block_on(tool.invoke(serde_json::json!({"run_in_background": true, "command": "true"})));
    assert!(err.is_err(), "裸模式 Bash 傳 run_in_background 應錯誤，實際: {err:?}");
    assert!(err.unwrap_err().to_string().contains("run_in_background"));
}

/// FR-021-08／AC-021-14：裸模式系統提示只含身分句、CWD、Date（AC-021-14）。
#[test]
fn bare_system_prompt_parts() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let model = Arc::new(CapturingModel { prompts: Arc::new(std::sync::Mutex::new(Vec::new())) });
    let agent = Agent::new(model, Arc::new(Settings::default())).with_bare(true);
    let parts = agent.system_prompt_text(&Scratchpad::default(), None).unwrap();
    assert!(parts.contains("You are ommd, an AI assistant running in the terminal."));
    assert!(parts.contains("CWD:"));
    assert!(parts.contains("Date:"));
    assert!(!parts.contains("scratchpad"), "裸模式不注入 scratchpad 說明段");
    assert!(!parts.contains("Output style"), "裸模式不注入輸出風格");
}

/// REQ-310 裁決 12：指示檔位於分段中間；有與沒有指示檔時，其餘位元組相同。
#[test]
fn claude_md_sits_between_before_and_after_segments() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let model = Arc::new(CapturingModel { prompts: Arc::new(std::sync::Mutex::new(Vec::new())) });
    let agent = Agent::new(model, Arc::new(Settings::default()));
    let without = agent.system_prompt_text(&Scratchpad::default(), None).unwrap();
    crate::agent::system_prompt_parts::write_claude_md(&agent.claude_md, Some("MARK-SEG".to_string()));
    let with = agent.system_prompt_text(&Scratchpad::default(), None).unwrap();
    // 有指示檔：只多一個 "MARK-SEG" 元素（前後以 \n\n 分隔），其餘位元組與沒有指示檔時相同。
    assert_eq!(with.replacen("MARK-SEG\n\n", "", 1), without, "指示檔之外的位元組必須相同");
    assert!(with.contains("MARK-SEG"), "指示檔應出現在系統提示中");
}

/// REQ-310 FR-310-17／裁決 12：重新載入只換指示檔那一段；之後的新迴圈讀到共用儲存的新內容。
/// 測試 HOME 不載入自動探索的指示檔，因此重新載入後指示檔為空。
#[tokio::test]
async fn reload_replaces_only_the_claude_md_segment() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = isolated_home();
    set_home(_home.path());
    let model = Arc::new(CapturingModel { prompts: Arc::new(std::sync::Mutex::new(Vec::new())) });
    let agent = Agent::new(model, Arc::new(Settings::default()));
    crate::agent::system_prompt_parts::write_claude_md(&agent.claude_md, Some("MARK-LOOP".to_string()));
    let mut loop_ = agent.new_loop("sid-reload", &Scratchpad::default()).await;
    assert!(loop_.system_prompt_text().unwrap().contains("MARK-LOOP"));
    // 對照組：沒有重新載入時，內容不變。
    assert!(loop_.system_prompt_text().unwrap().contains("MARK-LOOP"));
    loop_.reload_claude_md();
    assert!(!loop_.system_prompt_text().unwrap().contains("MARK-LOOP"), "重新載入後指示檔應換成磁碟內容");
    assert_eq!(crate::agent::system_prompt_parts::read_claude_md(&agent.claude_md), None);
    // 之後的回合（新迴圈）讀到共用儲存的新內容。
    let next = agent.new_loop("sid-reload-2", &Scratchpad::default()).await;
    assert!(!next.system_prompt_text().unwrap().contains("MARK-LOOP"));
}

static TASK_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// REQ-195：預設會話註冊四項 Task 工具、不含 todowrite；從真實 Agent 工具清單斷言。
#[test]
fn task_tools_registered_by_default() {
    let _env = TASK_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _dir = isolated_home();
    set_home(_dir.path());
    unsafe {
        std::env::remove_var("OMD_ENABLE_TASKS");
        std::env::remove_var("CLAUDE_CODE_ENABLE_TASKS");
    }
    let model = Arc::new(CapturingModel { prompts: Arc::new(std::sync::Mutex::new(Vec::new())) });
    let agent = Agent::new(model, Arc::new(Settings::default()));
    let names: std::collections::BTreeSet<String> = agent.tools.keys().cloned().collect();
    for n in ["taskcreate", "taskget", "tasklist", "taskupdate"] {
        assert!(names.contains(n), "預設應註冊 {n}，實際: {names:?}");
    }
    assert!(!names.contains("todowrite"), "預設不得含 todowrite，實際: {names:?}");
}

/// REQ-195：`*_ENABLE_TASKS=0` 時只保留 todowrite，不註冊四項 Task 工具。
#[test]
fn task_tools_disabled_when_enable_tasks_is_0() {
    let _env = TASK_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _home = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _dir = isolated_home();
    set_home(_dir.path());
    unsafe { std::env::set_var("OMD_ENABLE_TASKS", "0") };
    let model = Arc::new(CapturingModel { prompts: Arc::new(std::sync::Mutex::new(Vec::new())) });
    let agent = Agent::new(model, Arc::new(Settings::default()));
    let names: std::collections::BTreeSet<String> = agent.tools.keys().cloned().collect();
    assert!(names.contains("todowrite"), "設 =0 時應保留 todowrite，實際: {names:?}");
    for n in ["taskcreate", "taskget", "tasklist", "taskupdate"] {
        assert!(!names.contains(n), "設 =0 時不得註冊 {n}，實際: {names:?}");
    }
}

/// REQ-195：名稱實例化路徑（--tools / settings.tools）認得四項 Task 工具。
#[test]
fn task_tools_found_by_name() {
    let _env = TASK_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        std::env::remove_var("OMD_ENABLE_TASKS");
        std::env::remove_var("CLAUDE_CODE_ENABLE_TASKS");
    }
    let settings = Arc::new(Settings::default());
    let manager = Arc::new(crate::subagent::SubagentManager::new(Settings::default()));
    let plan_mode = crate::plan_mode::PlanModeState::new(settings.permissions.mode);
    let find = |name: &str| -> Vec<String> {
        get_tools_by_names(&[name.to_string()], manager.clone(), Arc::clone(&settings), &plan_mode)
            .iter()
            .map(|t| t.name())
            .collect()
    };
    assert_eq!(find("taskcreate"), ["taskcreate"]);
    assert_eq!(find("taskget"), ["taskget"]);
    assert_eq!(find("tasklist"), ["tasklist"]);
    assert_eq!(find("taskupdate"), ["taskupdate"]);
}

/// SA-355 c-2b／c-2a 審查：子代理的 Agent（build_exec_agent）看得到父代理的「不再詢問」規則；對照組：父代理沒有規則。
#[test]
fn exec_agent_for_subagents_sees_the_parent_session_rules() {
    struct Quiet;
    #[async_trait::async_trait]
    impl Model for Quiet {
        async fn generate(&self, _: &str, _: Option<Vec<serde_json::Value>>) -> anyhow::Result<Generation> {
            anyhow::bail!("unused")
        }
        async fn stream(&self, _: &str, _: Option<Vec<serde_json::Value>>) -> anyhow::Result<Pin<Box<dyn futures::Stream<Item = anyhow::Result<oh_my_moda_model::traits::GenerationChunk>> + Send>>> {
            anyhow::bail!("unused")
        }
    }
    let seen = |parent: &Agent| {
        parent.build_exec_agent("general-purpose").session_rules.applied_to(&Settings::default())
            .is_some_and(|s| s.permissions.allow.iter().any(|r| r == "WebFetch(domain:x.com)"))
    };
    let parent = Agent::new(Arc::new(Quiet), Arc::new(Settings::default()));
    assert!(!seen(&parent), "對照組：沒有規則時子代理的 Agent 沒有規則");
    parent.session_rules.add("WebFetch(domain:x.com)");
    assert!(seen(&parent), "父代理的規則應在建出的子代理 Agent 看得到");
}
