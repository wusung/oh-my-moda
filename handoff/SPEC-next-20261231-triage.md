**Task ID:** SPEC-next-20261231
**From:** lead（wD:pT）
**To:** triage（wD:pF8）

# 把接下來要派的任務寫到可以直接派工

REDO-followup 五項全部採用。SA-220 的規格寫得很好，請用同樣的程度準備下列任務，swe 一空出就能派。

## 依序處理

1. **SA-050 第 2 批**（安全，下一個派）：單在 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-batch2-lead.md`。請列出所有自行讀取使用者、專案、local 設定或自動探索內容的程式位置（檔案:行號），標明是否已經過 `candidate_paths`。包括設定檔重新載入、`env`、statusLine、自動記憶、MCP 三層、skills、命令、代理、已安裝外掛、CLAUDE.md／AGENTS.md、`--add-dir`。這份清單漏一處就是漏洞，請逐一讀碼。
2. **D-350**（讀端關閉時 panic）：採用覆蓋巨集的修法。補上 `writeln!(stdout)?` 等不經巨集的輸出位置，標出 `-p` 路徑上會變成 exit 1 的，並確認 `main.rs` 的行數上限。
3. **D-351 與 D-352**：併成一張小單的規格。ac14 與 boot1 照你的建議，改等待條件、加診斷訊息。
4. **D-347**，之後 **D-341、D-342**：根因、檔案與行號、測試、互斥的任務。

## 限制

- 只讀碼與寫規格，不改程式，不跑 `cargo test`、`cargo build`；不執行 `ommd plugin uninstall`、`ommd purge`。
- 不刪除仍被交接單引用的腳本與 log；要清沙盒時，先把關鍵輸出寫進單裡。
- 每完成一項就更新 Reply 並通知 lead，不要等全部做完。

## Reply

Received（triage）：`git log -1 --format=%h main`＝66a02d27a。行號以此為準。

### 3. D-351＋D-352 小單規格

**更正（重要）：** `ac14_big_then_small_sigterm`（run 52617528154，commit `51fdc2a253ad`）**就是 D-325**，是產品缺陷（切換逐行輸入時 Enter 卡住），已由 PR #1017（`85ff951c8`）修正；該失敗 commit 不含此修正。我上一輪「推定為測試等待條件」是錯的。**ac14 不改等待條件。**

`<c>`＝`oh-my-moda/crates`。

| # | 檔案 | 改什麼 |
|---|---|---|
| D-351 | `<c>/oh-my-moda-agent/src/loop_/events.rs:46` | `self.event_model.clone().unwrap_or_default()` 改為 `self.event_model.clone().unwrap_or_else(\|\| self.primary_model_name())`（`primary_model_name` 在 `loop_/generate.rs:139`，`pub(super)`，`events.rs` 同屬 `loop_` 可呼叫）。不要改成在子代理設 `event_model`（`loop_/interrupted.rs:39` 把它當旗標） |
| D-351 測試 | `<c>/oh-my-moda-cli/tests/it/sa039_forward_subagent_text.rs`（321 行） | `sa039_forwards_subagent_text_with_parent_tool_use_id`（:244）加斷言：轉發事件 `message.model` 等於 `run_agent_tool_flow` 使用的模型名；另加子代理指定不同模型的案例，斷言回報子代理的模型 |
| d202 | `<c>/oh-my-moda-cli/tests/it/d202_pre_tool_context.rs:141` | `!text.contains("yy")` 改 `!text.contains(&"y".repeat(10))`（暫存路徑 `ommd-d196-XXXXXX` 的隨機字元可能含 `yy`） |
| ac08 | `<c>/oh-my-moda-cli/tests/it/req285_input_echo.rs:73-74` | 讀 `out` 前輪詢到檔案含 `ESC[?2004l`（20 ms 間隔、10 秒上限），逾時才斷言失敗。`pipe-pane` 的 `cat >>` 非同步。根因為讀碼推定 |
| ac08 同類 | `req285_ac14_exit.rs` 讀同一種輸出檔處 | 套用同一個等待函式（放 `d198_support`），斷言內容不變。預防性，非本次失敗原因 |
| boot1 | `<c>/oh-my-moda-cli/tests/it/boot1_default_interactive.rs:200` | 斷言訊息改為 `"exactly one /v1/messages POST expected; bodies={}"`，印出全部 body。**根因未查明，本單只加診斷，不改預期值** |

- **驗收：** D-351 新斷言在修改前失敗、修改後通過；其餘 PR 的 CI 通過，斷言沒有放寬。boot1 再次失敗時用印出的 body 判定（重試或背景請求），在此之前不結案。
- **大小：** 產品 1 行，測試約 60 行。
- **互斥：** 開啟中分支是否改 `events.rs` 未逐一比對，派工時用 `git diff main...<分支> --name-only` 核對。`req285_*`／`d198_support` 與改底部列的單小心合併。
- **pm：** backlog D-352 描述要移除 ac14（已由 D-325 涵蓋）。

### 1. SA-050 第 2 批：讀取位置清單

讀碼盤點（兩路獨立，基準 crates 同 `66a02d27a`），以關鍵字搜尋加逐檔抽讀，**不是呼叫圖分析**；未執行。
路徑相對 `oh-my-moda/crates/`：`cfg`＝`oh-my-moda-config/src`，`ag`＝`oh-my-moda-agent/src`，`cli`＝`oh-my-moda-cli/src`。「CP」＝是否經 `candidate_paths`（`cfg/settings/inspect.rs:29`）。

#### 照原派工單做仍會漏的四點（lead 要改設計）
1. **啟動順序：** `cli/main.rs:125` `settings_env::apply` 早於 `:126` `apply_config`；受限狀態到 `cli/setup.rs:477` 才決定，使用者層 `env` 已寫進行程。
2. **參數傳不到：** 約 15 處直接呼叫 `Settings::load()`／`load_with_report(false)`，另有建構子內直接掃磁碟。建議改為 `cfg` 內行程全域 `restricted::active()`（比照 `safe_mode`），在 `main.rs:125` 之前決定；`Preview::new`、`project_allow::find` 另收顯式參數（respawn 用紀錄的旗標）。
3. **自組清單：** `block.rs`、`autocompact_window.rs`、`known_marketplace.rs` 不經 CP。
4. **背景工作階段：** `cli/commands/background/daemon.rs:34-37` 只有 `keep_safe_mode`；以環境變數啟用時，`respawn`／`attach`（`attach.rs:42`、`respawn.rs:69,93`）在別的 shell 會失去限制。要把 `--restricted` 寫進紀錄的 argv。

`--bare` **不能沿用**：漏掉多條路徑，且會連 `--settings` 的 hooks 一起擋。

#### A. 經 CP（過濾 `candidate_paths` 且旗標夠早即涵蓋）
`cfg/settings/layer_merge.rs:353,362`（全部鍵）、`settings/local_main.rs`、`settings_env.rs:38,147`、`settings/inspect.rs:74,95`、`settings/broken_files.rs:41`、`denied_mcp.rs:165`、`mcpjson_choices.rs:90`、`mcp_events.rs:81`、`company_announcements.rs:18`、`claude_md_excludes.rs:18`、`trusted_rules.rs:24`、`shell/project_env.rs:28,39`、`retention.rs:64`、`cli/statusline.rs:131`（每次提示前重讀並執行 statusLine）、`cli/remote_control/host_tools.rs:47`（每條連線重讀）、各子命令（`usage`、`vim`、`insights`、`sandbox`、`doctor`、`auth`、`auto_mode`、`purge`、`mcp/health`）。
部分經 CP：`cfg/settings/layer_merge/project_allow.rs:63-104`（`find` 另外 push custom，影響信任對話框）。
專案層候選還包含 `ommd.{json,yaml,yml}`，不只 `.claude/`、`.ommd/`。

#### B. 不經 CP：設定鍵（要改）
| 檔案:行號 | 鍵 | 處理 |
|---|---|---|
| `cfg/block.rs:39,98` | `blockReads/WritesOutsideWorkingDirectories` | 清單改由 CP 產生 |
| `cfg/block.rs:144,172`（`block/fixed_dirs.rs:40,51`） | `additionalDirectories`（影響沙箱可寫範圍；`OnceLock` 快取） | 同上；旗標須在首次呼叫前設定 |
| `cfg/autocompact_window.rs:140` `settings_candidates`，使用者：`:225`（`cli/setup.rs:302`）、`ag/loop_/auto_compact.rs:51`、`cfg/auto_memory.rs:41`、`session_recap.rs:27,43`、`show_turn_duration.rs:21`、`always_thinking.rs:22` | autoCompact*、`autoMemoryEnabled`、`sessionRecap`、`showTurnDuration`、`alwaysThinkingEnabled` | 改由 CP 產生；非受限行為不可變（順序與 CP 不同、不含 YAML） |
| `cli/commands/plugin/install/known_marketplace.rs:15` | `extraKnownMarketplaces` | 回傳 false |
| `cli/commands/auto_mode/reset.rs:123-205` | `autoMode`（會改寫檔案） | 受限時拒絕 |

#### C. 寫入端（受限時拒絕寫入或只改本次會話）
`cfg/permission_rules.rs:403,463,506`（`/permissions`，`ag/slash_commands.rs:401`）、`cfg/settings/statusline.rs:56,96,124`、`cfg/autocompact_window.rs:156,202`、`cli/commands/recap.rs:124`、`ag/slash_commands/output_style.rs:27`（`-p` 亦呼叫）、`cfg/local_rules.rs:55,66`／`ag/session_rules.rs:58`（「不再詢問」）、`cli/commands/import.rs:146-270`。

#### D. 自動探索（FR-050-07，全部不經 CP）
| 檔案:行號 | 載入什麼 | 處理 |
|---|---|---|
| `ag/agent/claude_md_load.rs:44` `load_scoped`（含 `claude_md.rs:55,137`、`claude_md/rules.rs:56`、`imports.rs:89`） | 使用者／專案 `AGENTS*.md`、rules、`@import`。啟動階層**不讀 `CLAUDE.md`** | 只載 managed（`claude_md.rs:153` 照常）。壓縮後重讀（`loop_/claude_md_reload.rs:12`、`auto_compact.rs:181`、`cli/interactive/compact_command.rs:26`）一併涵蓋 |
| `ag/claude_md.rs:190`、`rules.rs:77` | `--add-dir` 指示檔與規則 | 需裁決 |
| `ag/loop_/mention_files.rs:47` → `ag/mentions/memory.rs:18,38` | `@檔案` 時子目錄 `AGENTS.md`／`CLAUDE.md`（**bare 也沒擋**） | 回空 |
| `ag/code_review/command.rs:32`、`ultra.rs:111,127`、`review_rules.rs:125,157` | 指示檔、`REVIEW.md`（`/code-review`、`-p`、背景審查、ultrareview；獨立入口） | 只給 managed |
| `ag/auto_memory.rs:23`、`ag/tool/memory.rs:34,188`；寫入 `ag/agent.rs:701-710` | `MEMORY.md`／`OMMD_MEMORY_DIR` | 不讀；寫入需裁決。在 `cfg/auto_memory.rs` 判定處擋可兩者一起 |
| `ag/skill_catalog/sources.rs:35`（`tool/skill/binding.rs:15`、`subagent/preload.rs:63`） | 使用者與各層 skills、commands、`skills.paths` | 只留 `--plugin-dir` 與 custom／managed 的 `skills.paths`（相對路徑會指進專案） |
| `cli/session_agent.rs:336,354` → `ag/subagent/files/mod.rs:183`；`cli/commands/doctor/agent_files.rs:23` | `.claude/agents`（含 hooks、MCP、permissionMode） | `include_project=include_user=false`，不要回 None |
| `cli/session_agent.rs:89,112,267` | **會話紀錄裡存的代理 prompt**（先前非受限會話取自專案代理檔） | 找不到定義時不得套用存檔值 |
| `cfg/output_style.rs:154,264,284`（`ag/agent.rs:300`，每個 `Agent::new`） | `~/.claude` 與各祖先目錄的 output-styles；專案同名檔會蓋掉 `--settings` 指定的 | 只留內建與 managed |
| `cli/setup.rs:124,172` `resolve_mcp_config` → `commands/mcp/session_load.rs:78,88`、`mcp/config.rs:115-157`、`config/local_store.rs:13`、`session_load/user_choices.rs:19` | `~/.claude.json`、`~/.claude/mcp.json`、`~/.ommd.json`、`.mcp.json`（**bare 沒擋**） | 比照 `strict_mcp_config` 整段跳過，含核准詢問；`--mcp-config` 照常 |
| `cli/commands/mcp/config.rs:239` `list_all` | `mcp list/get/login` 會啟動伺服器 | 不連線、不啟動 |
| `cli/session_plugins.rs:19,59`（呼叫端 `interactive.rs:132`、`commands/default.rs:197`、`remote_control/host_tools.rs:62`） | 已安裝外掛的 skills、hooks | 直接返回；`--plugin-dir`／`--plugin-url`（`interactive/plugins.rs:9`、`default.rs:325`）照常 |
| `cli/commands/plugin/state.rs:74,89`、`plugin/mod.rs:79`、`commands/hooks.rs:34` | registry（含寫回 redirect、列出 hooks） | 不寫回、不列出 |
| `ag/loop_/accepted_program_gate.rs:18`、`cfg/accepted_programs.rs:62,76` | `~/.moda/accepted-programs.json`，會把 Unmatched 提升為 Allow | 建議不採用放行 |

**不可過濾（保護用途）：** `cfg/block.rs:214`、`ag/tool/sandbox.rs:133`、`tool/sandbox/policy.rs`、`tool/sandbox/bwrap.rs:134`、`cfg/permission/protected/names.rs`。
**保留：** 信任清單 `cfg/trust.rs`、remote 授權金鑰、憑證庫與 MCP 憑證、`--config`、`--settings`。

#### E. 派工前要 lead／pm 裁決
1. 沒有 `--settings` 但啟動環境帶 `OMMD_SETTINGS_FILE`，是否仍算 custom（現行照讀）。
2. `--add-dir` 的指示檔與規則是否載入（FR 只明列 skills）。
3. 受限時 `cleanupPeriodDays` 讀不到使用者值，改用 30 天會**刪掉**原設定較長者的舊逐字稿。建議受限時暫停清理。
4. 自動記憶擷取是否寫入（FR-050-09 又把記憶目錄列為可寫例外）。
5. `mcp`、`plugin` 管理子命令在受限時的行為。
6. FR 未列的 `ag/agent.rs:625` `capture_environment`（在不信任 repo 執行 git 並注入）與 `agent.rs:634` 專案慣例取樣。

#### F. 建議改動順序與測試
- Commit 1：`restricted::active()`（`main.rs:125` 前）→ CP → `settings_candidates`、`block.rs` → 寫入端 → 背景紀錄 → bypass 拒絕。
- Commit 2：指示檔三入口、記憶、skills、代理、output style、MCP、外掛、存檔代理 prompt、accepted-programs。
- AC-050-07／08 之外加對照：使用者層 `env`、子目錄 `@` 引用、code review、`--resume` 存檔代理、output style、壓縮後、子代理、環境變數啟用後 respawn。AC-050-08 的 `CLAUDE.md` 對照組在啟動階層本來就不出現，要用 `AGENTS.md`。
- 大小（估）：比原估 250～350 行大，約 400～600 行。建議仍分兩個 commit 各自審。

#### 順帶發現（不屬本單，讀碼未實測）
只用 `OMMD_SIMPLE`／`CLAUDE_CODE_SIMPLE` 啟用時 `args.bare` 仍為 false（`cli/setup.rs:232` 只改區域變數），代理檔與外掛照載、壓縮後重讀載回完整指示檔。

### 2. D-350 派工規格（大小 S～M，可派）

行號對應 main `c1581ea32`；路徑省略 `oh-my-moda/crates/oh-my-moda-`。只讀碼。
**結論：** 覆蓋四個巨集後，`-p` 路徑上沒有 stdout 的 `?`／`unwrap` 寫入點（不會變成 exit 1）。**仍有一處 panic：** `tracing-subscriber` 0.3.23 寫 stderr 失敗時在函式庫內呼叫 std `eprintln!`（`fmt_layer.rs:1053`），crate 根的巨集蓋不到。

**要改**
1. 新增一份 `oh-my-moda/crates/out_macros.rs`（開頭 `#![allow(unused_macros)]`）。定義 `println!`、`print!`、`eprintln!`、`eprint!`，各加 `#[cfg(not(test))]`，展開為 `::std::io::Write::write_fmt(&mut ::std::io::stdout(), ::std::format_args!($($t)*))`（stderr 同理），保留 `println!()` 空參數分支；`BrokenPipe` 忽略，其他錯誤照舊 panic。
2. 七個 crate 根（`cli/src/main.rs`，`cli`、`agent`、`config`、`hooks`、`model`、`ui` 的 `lib.rs`）加 `#[macro_use] #[path = "../../out_macros.rs"] mod out_macros;`，**必須在所有 `mod` 之前**（放錯不會編譯失敗，只會靜默用回 std）。`main.rs` 現 197 行、上限 200：一行寫法 198，rustfmt 拆三行為 200，沒有餘裕。
3. `cli/src/app.rs:300-307`：tracing builder 加 `.log_internal_errors(false)`；合併成「先算 level、建一個 builder」，`async_main` 不得超過 baseline 444 行。
4. `cli/src/interactive.rs:90` `io::stdout().flush().unwrap()` → `let _ =`。
5. `cli/src/remote_control/client.rs:227` `flush()?` → `let _ =`（寫入失敗後緩衝仍在，後續 flush 會再回 `BrokenPipe`）。

**不用改：** 其餘不經巨集的寫入都是 `let _`（已忽略），或是詢問提示的 `?`（寫不出提示時視為不核准，安全）。詢問提示主要在 `loop_helpers.rs:6-7`、`select_menu.rs`、`workspace_trust/dialog.rs`、`mcp/login.rs:84`、`mcp/add.rs:123`、`import.rs`、`purge.rs`、登入流程。`render.rs` 的 `flush().unwrap()` 沒有呼叫端。`mcp`、`skills` 沒有列印。`dbg!`、`to_writer` 到 stdout 未找到。

**測試：** `cli/tests/it/broken_pipe.rs`（`main.rs` 的 `mod boot3_hooks;` 後登記；本機 stub；啟動子行程前先 drop 讀端）：
- `-p` text／json／stream-json（大量內容）、`-p --replay-user-messages`：exit 0、stderr 無 `panicked`。
- `--version`、`plugin list`：exit 0。
- `-p` 端點錯誤（stdout 關閉、stderr 關閉各一）：結束碼與未關閉時相同。
- `-p --verbose` 且 stderr 關閉：不是 101。
- `-p` 加會寫標記檔的 Stop hook、stdout 關閉：標記檔存在（收尾有跑完）。
- `interactive.rs:90`、`client.rs:227` 需 PTY／遠端，選做；不做要在 PR 註明未驗。

**大小：** 實作約 60 行、測試約 120 行。**驗收：** backlog D-350、CI 全綠、module_lint。
**互斥（皆為少量行衝突，不必硬排隊）：** PR #1106（`ui/lib.rs`）、#1097（`interactive.rs`）、#1107／#1108（`tests/it/main.rs`）；worktree `SA-053-swe-20262775`（`app.rs`、`interactive.rs`）、`SA-346-swe-20262788`（`lib.rs`、`interactive.rs`）（是否仍在進行未確認）；SA-220（`main.rs`）。

### 4a. D-347 派工規格（大小 S，可派）

路徑相對於 `oh-my-moda/crates/`，只讀碼。
**根因：** `agent/src/loop_/post_tool_hook/rewrite.rs:99-107` 欄位表沒有 `NotebookEdit`，落到 `replacing the output of … is not supported`；`:128-146` `build` 的 `_` 分支按 MCP 結果處理，只放行 `check` 不夠。hook 收到的 `tool_response` 是 `{success,path,operation,cell_id}`（`post_tool_hook/response.rs:93`、`tool/notebook_edit.rs:65-70`）。
**修改（都在 `rewrite.rs`）：**
1. 新增 `const NOTEBOOK: &[Field]`：`/path`（字串必要）、`/operation`（`replace`／`insert`／`delete`，必要）、`/cell_id`（字串必要）、`/success`（布林選填）。
2. `check` 加 `"NotebookEdit" => NOTEBOOK`。
3. `build` 加 `NotebookEdit` 分支：只取 `path`、`operation`、`cell_id`，固定 `success: true`。
**lead 確認：** 欄位沿用 ommd 自己的 `tool_response`；CC 的輸出欄位名未確認，要對齊形狀另開單（同改 `response.rs`）。
**測試：** `post_tool_hook/rewrite/tests.rs`：`sa346_every_tool_response_can_be_written_back` 加 `NotebookEdit` 列；新增 `d347_notebook_rewrite_keeps_only_its_fields`（多餘的 `SECRET` 欄位不出現）；`sa346_mismatches_name_only_the_fields` 加缺欄位與 `operation` 錯值。新增 `cli/tests/it/d347_notebook_rewrite.rs`（`main.rs` 登記）：`d347_replaced_output_reaches_the_model`（請求含取代值、檔案仍已修改、stderr 無 `is ignored`）、`d347_without_the_field_the_model_gets_the_original`。
**文件：** `docs/usage.md:3946` 欄位表加一列；`docs/notes/swe/D-347.md`；sa 更新 REQ-188 FR-188-13 的「待實作」。
**驗收：** AC-188-15 與對照組；欄位不符時模型收到原結果並印一行警告。**大小：** 程式約 15 行、測試約 100 行。
**互斥：** `docs/usage.md`（D-346、SA-116 PR #1108）、`tests/it/main.rs`（PR #1108、#1107、#1106、#1097）。backlog 註記排在 SA-384 之後；比對檔案看不到共同程式檔，可提前，由 lead 決定。

### 4b. D-341（**先不可派：需 sa 補測與改條文**）

**現象描述要修正：** `--worktree` 啟動的會話記錄的 cwd 已是 worktree（`cli/src/main.rs:147-156` 先 chdir），主樹 `--continue` 依碼推定找不到。會中的只有「主樹啟動、中途 `EnterWorktree`」的會話，CC 在此情境**未實測**（R12 只測 `--worktree`）。
**根因：** `cli/src/app.rs:494-498` → `most_recent_for_cwd`（`agent/src/cli_session_store.rs:271`；`cli/src/session.rs:281-288` 同寫法）只比對建立時的 `record.cwd`，不看 `tool/worktree_access/state.rs`。
**sa 要做：** 實測 CC（`EnterWorktree` 後結束，分別在主樹與 worktree `--continue`）。若同 R12：AC-189-19 第 3 點改為「在該 worktree 內 `--continue` 恢復同一會話，主樹 `--continue` 不載入（互動開新會話；`-p` 無其他會話 rc=1）；`--resume <id>` 不變」；新增 FR-189-30「`--continue` 依會話目前所屬目錄挑選」；裁定狀態驗證不過時歸屬（建議退回建立目錄）。若 CC 主樹仍找得到，本單改 Rejected。
**實作（條文定案後）：** `state.rs` 新增 `peek(id)`（讀檔＋`verify_at`，不改行程狀態）；新檔 `cli/src/session_continue.rs` 的 `most_recent(store, cwd)`；`app.rs:498` 改呼叫（`async_main` 在 module baseline 444 行，不得變長）。
**測試（`d235_worktree_state.rs`）：** 改 `l8_continued_session_can_leave`（在 worktree 內執行）；新增 `l8_continue_in_main_tree_skips_worktree_session`、`l8_continue_after_keep_finds_it_in_main_tree`；調整 `l3_new_and_forked_sessions_cannot_leave` 的 `--continue --fork-session` 一例。
**其他：** `docs/usage.md:2855`。大小 S（程式約 40 行、測試約 60 行）。互斥：SA-364（`app.rs`、`state.rs`、REQ-189，建議排其後或併給同一 swe）、SA-384（可能改 `app.rs`，推定）。

### 4c. D-342 派工規格（大小 S，可直接派；根因為推定）

**根因：** `model/src/tls/connection_hint.rs:18-34` 只在錯誤鏈含 `AlertReceived(CertificateRequired)` 給提示；`client_timeouts.rs:106-109` 併進該次 message；`retry.rs:123-143`、`:169-174` 重試迴圈丟掉前次錯誤，`give_up` 只用最後一次。**未確認：** 第一次嘗試是否帶 alert；若兩次都是 `Canceled`，本修法無效。
**修改（同一 PR）：**
1. `retry.rs::run`：`OMMD_DEBUG` 非空時每次失敗印「嘗試序號＋錯誤鏈」到 stderr（寫法比照 `thinking.rs:228-230`）。
2. `error.rs:223` `TransportError` 加 `hint: Option<String>`；建構處補欄位：`client_timeouts.rs:109`、`client_timeouts/api_timeout.rs:64`、`anthropic/sse_error.rs:93`、`retry/classify/tests.rs:13`、`anthropic/sse_end/tests.rs:4`。
3. `run` 記住第一個提示傳給 `give_up`；最後錯誤沒有提示時接 `; <hint>`，有則不重複；`run` 維持 100 行內。
**測試：** 新增 `model/src/retry/tests.rs`（假 `Attempt`／`RetryTimer`）：`d342_keeps_the_first_hint_after_retry`、`d342_does_not_duplicate_the_hint`、`d342_success_after_retry_is_unchanged`。`cli/tests/it/sa376_mtls.rs` 斷言不改，只在該 sandbox 設 `OMMD_DEBUG=1`（確認不影響同測試的密語檢查）。
**文件：** `docs/notes/swe/D-342.md`。**驗收：** 新單元測試與 `sa376_mtls*` 通過；CI 再失敗時 log 有第一次的錯誤鏈。單次通過不能證明已修好。**大小：** 程式約 35 行、測試約 70 行。
**互斥：** 開啟中 PR 與 D-340 沒看到改 `oh-my-moda-model/`；SA-361（`headersHelper`）可能碰 model client（未確認）。

### 裁決（triage，2026-12-31，推進器重推時補記）

**不需修：** 本單是寫規格單，不是缺陷單。四項已全部完成，lead 已採用；triage 不另派，各任務由 lead 依規格派工。4b（D-341）已由 `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md` 第二輪 1 取代。
