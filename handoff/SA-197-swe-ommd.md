**Task ID:** SA-197
**From:** lead（wD:pT） **To:** swe-ommd（pane wD:pDM）
**日期：** 2026-12-05（改寫版，取代同日先前版本）
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd`（分支 `SA-197-swe-ommd`；cwd：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd/oh-my-moda`）
**前情：** 前一版交接單在 31 分鐘內產生 67 個 tool call（全部唯讀）、0 個檔案修改。本版改為**分段實作**：每段完成即 `cargo check`＋commit，禁止長時間探索。

## 鐵律（本次不得違反）
1. **不做開放式探索**。下方「已驗證錨點」由 lead 於 2026-12-05 實測取得（`git show`／grep／sed 實跑），直接引用。錨點對不上時：該處**最多再自己 grep 1 次**；仍對不上 → 停下，在回覆列出差異，不要靠猜測推進。
2. **每完成一個段落就 `cargo check --workspace` 並 commit**（訊息以 `SA-197:` 開頭）。不得累積未提交工作超過一個段落。
3. 不跑 `cargo test`、`cargo build --release`；不 merge／push／rebase；不動 develop／main；`git add` 只加自己改的檔（禁止 `-A`／`.`）。
4. 不改 backlog、REQ 檔、`docs/`（`--help` 文字除外）、`.gitignore`。Hooks 被擋下 → 停下並在合併單註明，不得繞過。
5. REQ-197 全文在主 tree（**不在本 worktree**）：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-197-scratchpad.md`——只讀，不 commit。

## 已驗證錨點（2026-12-05 實測）
- session 建立：`crates/oh-my-moda-cli/src/session.rs` — `SessionStore::with_default_dir()`（:183）、`default_dir()`（:167）、`load_or_create(id)`（:270）、`messages_path`（:188）。main.rs 多處呼叫（grep `SessionStore::with_default_dir`：約 :1212、:1290、:1330、:1421、:1451、:2125 附近，以實際 grep 為準）。
- system prompt 組裝：`crates/oh-my-moda-agent/src/agent.rs` `Agent::run()` 內（約 :270 起）：`system_parts` 順序＝agent_type → `claude_md_content` → `system_prompt_append`；CLAUDE.md 內容由 `load_claude_md()`（:387）載入。**scratchpad 說明段插在 `claude_md_content` 之後、`system_prompt_append` 之前。**
- loop 注入：`crates/oh-my-moda-agent/src/loop_.rs`（system prompt 首條訊息 :611 附近；permission gate `fn permission_gate` :369；`run_pre_tool_use` 呼叫點 :752、:982；`run_stop` 呼叫點 :788、:1029）。
- hooks：`crates/oh-my-moda-hooks/src/hook.rs` — `run_pre_tool_use`（:98）、`run_stop`（:136）。**context JSON 在此函式內部建構**；最小改法＝從 `std::env::var("OMMD_SCRATCHPAD_DIR")` 讀，存在才加 `"scratchpad_dir"` 欄位。**不要改函式簽名**（4 個呼叫點 + 測試都不動）。
- Bash 工具子程序：`crates/oh-my-moda-agent/src/tool/bash.rs` `BashTool::invoke` 用 `tokio::process::Command` 繼承父程序環境 → **不需改 bash.rs**，只要 session 建立成功時 `std::env::set_var("OMMD_SCRATCHPAD_DIR", …)`。
- 權限判定：`permission_gate`（loop_.rs:369）→ `oh_my_moda_config::permission_rules::evaluate_rules` → `permission::decide`（`crates/oh-my-moda-config/src/permission.rs` :316）。bash 的 denyRead 走 `deny_read_hit`（:282）——scratchpad 豁免比照同模式做「路徑前綴命中」檢查。
- `OMD_DEBUG` 是現有 debug env（agent.rs:321、history.rs）；REQ 寫 `OMMD_DEBUG`——**兩者都接受**（`OMMD_DEBUG=1` 或 `OMD_DEBUG=1` 皆印 scratchpad 路徑）。
- `--bare` 旗標**不存在**（已 grep 確認）：本任務不新增 `--bare`；FR-03 的 bare 例外不適用，所有模式（含 `-p`）一律注入。
- REQ-172（blockWritesOutsideWorkingDirectories）**不存在於 crate**（grep 零命中）：不實作；在權限豁免程式碼旁註明 `// REQ-197-FR-02: REQ-172 exemption point` 即可。
- `Cargo.lock` 不在版控；`sha2` 可能需新增依賴——Windows 分支才需要：`#[cfg(windows)]` 專用；若離線無法取得 sha2，Windows 分支改用既有依賴實作並於合併單註明差異（Linux 驗收不受影響）。
- `/status` 指令不存在 → FR-07 只做 OMMD_DEBUG/OMD_DEBUG eprintln；合併單註明 `/status` 部分略過。

## 實作（依序；每段完成＝cargo check 綠＋commit）

**段 1：`crates/oh-my-moda-cli/src/scratchpad.rs`（新檔）＋ main.rs 宣告 mod**
- `pub fn establish(session_id: &Uuid, cwd: &Path) -> Result<PathBuf, ScratchpadError>`
  - root：`OMMD_TMPDIR` 非空則用之，否則 Unix `/tmp`、Windows `%TEMP%`。
  - Unix：`<root>/ommd-<uid>/`，`DirBuilder::new().mode(0o700)`；已存在 → 驗證（非 symlink、是目錄、`metadata.uid() == getuid()`），否則 Err。
  - slug：cwd 絕對路徑，分隔符替換為 `-`；空字串→`root`；Windows 改 `sha256(slug)[:16]`（見上）。
  - `<slug>/<session-id>/scratchpad/`：逐層 `create_dir_all` 前 `symlink_metadata` 驗證非 symlink；建成後 `fstat`/metadata 驗證為 dir 且（Unix）屬主本人。
  - 最終路徑長度 > 200 → Err（FR-08）。
- 單元測試（可用 tempdir 注入 root；`OMMD_TMPDIR` 可覆寫）：路徑組合、slug 規則、0700、symlink 拒絕、hash16 長度 16、失敗降級回傳 Err 不 panic。
- **驗收：`cargo check --workspace` 綠 → commit `SA-197: add scratchpad path module`**

**段 2：接線（session 建立/恢復 → Agent → system prompt → env）**
- main.rs：在每個 `load_or_create` 成功後、建立 Agent 前，呼叫 `scratchpad::establish(&id, &cwd)`；Ok(dir) → 記錄變數＋`std::env::set_var("OMMD_SCRATCHPAD_DIR", &dir)`；Err(e) → `eprintln!` 一次（含原因）、設為 None（本 session 停用，**不 panic**）。
  - （resume 既有 session 也重跑一次 establish：已存在→沿用，天然 idempotent。）
- `Agent` 加欄位 `pub scratchpad_dir: Option<PathBuf>`（預設 None；`new()` 初始化 None）。
- `agent.rs` `run()`：在 `claude_md_content` push 之後、`system_prompt_append` 之前，若 `scratchpad_dir` 為 Some，push 說明段，至少含：絕對路徑、優先用它而非 /tmp、內容隨 session 資料一起清除、交付物寫回專案。英文。
- main.rs 建立 Agent 後設 `agent.scratchpad_dir = …`（找同一處設 `system_prompt_append` 的地方，照抄模式）。
- OMMD_DEBUG=1 或 OMD_DEBUG=1 時於 establish 成功後 eprintln 印出 scratchpad 路徑。
- **驗收：`cargo check --workspace` 綠 → commit `SA-197: wire scratchpad into session and system prompt`**

**段 3：hooks JSON ＋ 權限豁免**
- `hook.rs`：`run_pre_tool_use` 與 `run_stop` 內建構 context JSON 處，若 `std::env::var("OMMD_SCRATCHPAD_DIR")` 為 Ok（非空）則 insert `"scratchpad_dir": <字串>`；否則不帶此欄位。不改簽名。若 hook.rs 單元測試快照完整 JSON，更新預期值。
- `loop_.rs` `permission_gate`：在 `evaluate_rules` 之後、`decide` 之前——計算本次呼叫的目標路徑集合：
  - `read`/`write`/`edit`/`notebookedit`：`tool_args["path"]`（字串時）；
  - `bash`：command 字串若**包含** scratchpad 絕對路徑前綴即視為命中（比照 `deny_read_hit` 前綴比對，不做 shell 解析）；
  - 全部落在 scratchpad 子樹內 且 `evaluate_rules` 結果不是 deny → 直接 `ToolPermission::Allow`；是 deny → 照舊走 deny。**deny 永遠優先。**
  - plan 模式（mode == plan）同樣放行（deny 仍優先）。
  - scratchpad 外路徑：完全照舊流程。
  - 獨立小函式 `fn scratchpad_exempt(...) -> bool`，附單元測試（路徑前綴、子樹邊界如 `/tmp/ommd-1000/slug/sess/scratchpad-xyz` 不可誤命中、deny 優先）。
- **驗收：`cargo check --workspace` 綠 → commit `SA-197: hooks scratchpad_dir field and permission exemption`**

**段 4：`--help` ＋ 收尾**
- clap 頂層 command（搜尋 `append_system_prompt` 所在的 Args/command 定義，約 main.rs:454 附近）：在 about/long_about/after_help 加 scratchpad 說明：路徑規則（`<tmp>/ommd-<uid>/<slug>/<session-id>/scratchpad/`、`OMMD_TMPDIR` 覆寫）、隨 session 清除、交付物寫回專案、bare 模式模型不會自動知道路徑（需自行設定 `OMMD_SCRATCHPAD_DIR`）。**不觸碰 docs/usage.md**（platform 批次處理）。
- 最終 `cargo check --workspace` 綠；貼最後 5 行真實輸出。
- **commit `SA-197: document scratchpad in --help`**

## 交付
1. 合併單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-197-merge-platform.md`：Task ID、分支、worktree、各段 commit、`cargo check` 最後 5 行、`git log --oneline develop..HEAD`、**FR→實作位置對照表**、AC 覆蓋狀態（哪些靠平台批次驗、哪些已單元測試）、已知限制（Windows 分支、REQ-172 未實作、`/status` 不存在、REQ 的 `OMMD_DEBUG` 與現有 `OMD_DEBUG` 雙接受）。
2. `herdr agent prompt wD:pT "SA-197 合併單已交"`（失敗就算了，推進器會偵測檔案）。

## 環境
`OMD_MAX_ITERATIONS=100`；hooks 生效；`OMMD_*` 為正式命名；worktree 基於 develop `dd83ca8`（落後 develop 屬預期，**不要** merge develop）。
