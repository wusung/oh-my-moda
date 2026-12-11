**Task ID:** REFAC-002-coord
**PR:** #47 https://github.com/wusung/oh-my-moda/pull/47
**分支：** REFAC-002-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REFAC-002-coord
**Head：** 918c57dab38765cff93d90c583aa5f3ecfa576ad
**標題：** REFAC-002：main.rs 拆模組（純搬移）
**開立：** task_pr.py 2026-12-10 13:16:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 純搬移——main.rs 由 5249 行降到 257 行，被刪的約 5000 行全數原封搬到同 crate 新模組（app.rs、args.rs、commands/*.rs、editor/*.rs、interactive.rs、tools.rs、setup.rs、session_helpers.rs）；crates/ 整體 +5239／−5164，淨增 75 行（mod/use 宣告、run() 簽名與呼叫）。

**Task ID:** REFAC-002
**分支：** REFAC-002-coord（已 merge origin/main，含 #45 REFAC-001）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REFAC-002-coord

純搬移，不改行為。

## 模組對照（crates/oh-my-moda-cli/src/）

| 檔案 | 行數 | 內容（原 main.rs item） |
|---|---|---|
| main.rs | 257 | use、mod 宣告、DEFAULT_SESSION_UUID、mod startup/ide/instance/remote_control、ommd_version（留原處：deploy-ommd.sh 以 grep OMMD_VERSION src/main.rs 判斷支援）、preprocess_print_argv、main、mod tests |
| args.rs | 694 | ForwardSubagentArgs、AgentPromptArgs、SubagentCommands、AFTER_LONG_HELP、Args、parse_permission_prompts、parse_permission_mode、validate_worktree_name、parse_tools、validate_session_name、Commands、PluginCommands、MarketplaceSubcommands、InstanceCommands |
| app.rs | 784 | async_main（前置流程＋子命令分派，分支各剩一行呼叫） |
| commands/memory.rs | 54 | Commands::Memory 分支本體 |
| commands/plugin/mod.rs | 112 | Commands::Plugin 前置流程（原樣，含 agent 建立；保留在 run 內以維持 drop 時點）＋ dispatch match（每 variant 一行） |
| commands/plugin/<variant>.rs | 9～99 | 17 檔：install、list、enable、disable、uninstall、update、validate、details、init、new、test、eval、marketplace、prune、restore_set_aside、tag、configure |
| commands/agent_prompt.rs | 71 | Commands::AgentPrompt 分支本體 |
| commands/forward_subagent.rs | 53 | Commands::ForwardSubagent 分支本體 |
| commands/subagent/mod.rs | 44 | Commands::Subagent 前置流程＋dispatch |
| commands/subagent/<variant>.rs | 13～25 | create、list、status、terminate、send |
| commands/session/mod.rs | 92 | Commands::Session 前置流程＋dispatch |
| commands/session/<variant>.rs | 17～45 | agents、attach、logs、stop、kill、rm、respawn |
| commands/default.rs | 320 | 無子命令（互動／-p）分支本體 |
| commands/instance.rs | 26 | Commands::Instance 分支本體 |
| commands/mod.rs | 8 | 子模組宣告 |
| editor/mod.rs | 221 | handle_vscode_insiders_mode、EditorState、EditorMode、SyntaxThemes 與 impl |
| editor/view.rs | 151 | render_editor、apply_syntax_highlighting |
| editor/keys.rs | 434 | handle_key_event、handle_*_mode、update_completion_status、execute_command、handle_ai_command、move_cursor_* |
| interactive.rs | 337 | display_welcome_screen、interactive_loop |
| tools.rs | 143 | get_effective_tools_tools、register_effective_tools |
| setup.rs | 228 | copy_dir、setup_worktree、check_restricted_dry_run、resolve_mcp_config、warn_auto_permission_prompts_once、load_settings、build_model、validate_model_override |
| session_helpers.rs | 220 | truncate_chars、first_user_summary、attach_history、ensure_active_session、pick_session_interactive、handle_from_pr、resolve_remote_session_name |

未刪任何 item（含疑似死碼）。未建 commands/plugin/common.rs：plugin 分支之間沒有共用的 helper 函式（各分支重複的 settings/agent 建立區塊是內嵌複本，合併屬邏輯改動，留待後續）。Memory（分支各 ~6 行）、Instance（各 2 行）、MarketplaceSubcommands（2 個 variant）為瑣碎或不足 5 個 variant，不拆。plugin 邏輯未移到 oh-my-moda-agent crate。

## 非搬移改動（全部機械性）

以「去空白後的非空行多重集合」比對舊 main.rs 與所有新檔：舊側只少 112 行，全數一一對應到新側「同一行前面加 `pub(crate) `」（49 個 item 標頭＋60 個 Args／ForwardSubagentArgs／AgentPromptArgs 欄位）與下列 3 行；新側其餘新增全是：
- `async fn async_main(args: Args)` → `pub(crate) async fn async_main(mut args: Args)`；`match args.command {` → `match args.command.take() {`（分支改以值傳 `args`；原本 match 會部分移出 args.command，無法再整個傳入。之後不再讀 args.command）
- plugin::run：`mut args`；`let _project = match args.project {` → `match args.project.take() {`（讓分支能借用 `&args`；之後不再讀 args.project）
- 8＋29 行分支呼叫 `[commands::]<名>::run(...)(.await);`、同數量 `run(...)` 簽名與結尾 `}`；外層變數以參考傳入：plugin 分支 `&args`（只讀 permission_prompts／safe_mode／fallback_model.as_deref()／strict_mcp_config／restricted，腳本逐一檢查）、`&mcp_config`（只做 `.clone()`）；subagent `&agent`（SubagentManager 方法皆 &self）；session `&session_manager`（方法皆 &self）。plugin 分支內的 settings/agent 都是分支內重新 let 的區域變數，非外層
- commands/{plugin,subagent,session}/mod.rs：29 行 `mod <variant>;`
- main.rs：8 行 `mod …;`、7 行 `use <mod>::*;`；commands/mod.rs：8 行 `pub(crate) mod …;`；editor/mod.rs：`mod keys; mod view; pub(crate) use keys::*; pub(crate) use view::*;`
- 44 行 `use crate::*;`、2 行 `use super::*;`

順序檢查：各新檔扣掉上述新增行並還原 pub(crate) 後，皆為舊 main.rs 的依序連續區塊（commands/* 本體只去掉 8 格縮排；多行字串內的行不動），未比對到的非空行＝0。
分支擷取：async_main 8 個分支與 plugin 17／subagent 5／session 7 個 variant 全數抽出，無留在原處者；各 match 都是所在函式最後一個述句（plugin 之後只有 `return;`），分支內 `return;` 搬進 run() 後語意相同；所在函式皆回傳 ()，分支頂層沒有 `?`。

## --help 等價（靜態）

args.rs 內 14 個 clap 相關 item（680 行，121 行 `#[..]` 屬性、168 行 doc comment）去掉 `pub(crate) ` 後與原 main.rs 逐位元組相同；`ommd_version` 留在 main.rs 原文不動。

## 驗證計畫

1. CI build-test：`cargo build --workspace` 通過；nextest Summary 與 main（cc16cb34）相同：560 passed、10 skipped，且通過測試名稱排序清單一致（第 1 個 commit 336943b3 已驗證：run 48477481552 全綠、560/10、名單 diff 為空）。
2. 上述多重集合／順序／clap 三項靜態檢查腳本輸出（見 PR 留言或交接單）。

**已合入：** PR #47 f21d31304bbd4ba4d6e9583d2eafa0373bb23a53（pr_merge.py）
