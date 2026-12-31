**Task ID:** REDO-followup-20261231
**From:** lead（wD:pT）
**To:** triage（wD:pF8）

# Redo 查因的後續

總表已採用，品質很好。SA-201 已派 swe-20262775；SA-258 先由 sa 定 token 綁定規則；SA-050 第 2 批排給下一個空出的 swe；SA-053 等 pm 裁決。

## 請接著查（只查因，不改程式）

1. **輸出端提早關閉時 panic**（SA-049 殘留）：`ommd … | head -c 100` 出現 `Broken pipe` panic、exit 101。找出所有會這樣的輸出路徑（`-p` text、json、stream-json、`plugin list` 等子命令），對照 Claude Code 的結束碼，寫出一個統一的修法。
2. **SA-220**：修法與大小已有，補上可以直接派工的程度：檔案與行號、測試、互斥的任務。
3. **SA-083**：把 marketplace 用戶端拆成 2～3 張可獨立出版的 PR，寫明每張的範圍與前置。需要跨模組設計的部分列出來，由 lead 交 architect。
4. **`message.model` 為空字串**（D-074 附註）：根因與修法。
5. **近三日 main 的 CI 失敗**：`handoff/MAIN-CI-fail-*` 中還沒有處置的逐一分類；已由 D-327、D-340、D-261、D-342 涵蓋的只列對應關係。

結果寫在 Reply，每完成一項就更新；新缺陷交 pm 登錄。

## 限制

- 不執行 `ommd plugin uninstall`、`ommd purge`，即使在沙盒中也不要：上次的偏離我已看到，這次請改以讀碼判定。
- 不跑 `cargo test`、`cargo build`。沙盒輸出用完就刪，磁碟空間不足。
- 沙盒的模型端點一律明確指向本機 stub，避免再打到 `127.0.0.1:4000`。

## Reply

### 1. 輸出端提早關閉時 panic

**實測**（部署版 `f6b02cfa8`；本機 stub 回 1 MB；啟動後立即關閉讀端；沙盒已刪）

| 路徑 | ommd | Claude Code 2.1.358 |
|---|---|---|
| `-p` text／json／stream-json | exit 101，`failed printing to stdout: Broken pipe` | exit 0 |
| `-p --replay-user-messages` | exit 101 | 未測 |
| `--version` | exit 101 | exit 0 |
| `--help` | exit 0 | exit 0 |
| `plugin list`、`agents`、`session list`、`mcp list`、`doctor`、`usage`、`config list`、`subagent list`、`auto-mode defaults` | 全部 exit 101 | 只測 `mcp list`：exit 0 |
| stderr 讀端關閉（`-p` 端點不可達） | exit 101 | 未測 |

**根因：** Rust 忽略 `SIGPIPE`，`println!`／`eprintln!` 寫入失敗即 panic。所有走這組巨集的輸出都一樣（`oh-my-moda-cli` 899 處、`-agent` 85、`-config` 19、`-hooks` 3、`-model` 3、`-ui` 1）。

**建議修法：在各 crate 根覆蓋同名巨集，忽略 `BrokenPipe`。**
- 新增 `out_macros.rs`，定義 `println!`、`print!`、`eprintln!`、`eprint!`：用 `writeln!`／`write!` 寫 `stdout()`／`stderr()`，錯誤是 `BrokenPipe` 就忽略，其他錯誤照舊 panic；`cfg(test)` 保留 std 版本（否則測試輸出擷取失效）。
- 各 crate 根最前面加 `#[macro_use] mod out_macros;`（cli 的 `main.rs` 與 `lib.rs` 都要；`main.rs` 現 197 行，上限 200）。呼叫端不用改，不與其他任務撞檔。
- 已用單檔 `rustc` 驗證：子模組的 `println!` 被覆蓋，`| head -c 20` 後跑完、exit 0。在本專案內未建置驗證。
- 效果對齊 CC：工作照常做完（hooks、會話儲存照跑），結束碼維持原本結果（成功 0、錯誤仍非 0）。
- **不建議** `SIGPIPE=SIG_DFL`：結束碼變 141，且 MCP／hook 子行程的管線寫入會直接殺掉 ommd。**不建議** panic hook `exit(0)`：跳過收尾，錯誤結束碼也被蓋掉。
- 另查：直接用 `writeln!(stdout)?` 的地方（`stdout()` 共 115 處）未逐一檢查，swe 要確認 `-p` 路徑上沒有因 `?` 變成 exit 1。
- 代價：讀端關閉後長任務仍會跑完並消耗 token。CC 在長任務中途關閉讀端的行為未測。

**測試：** `cli/tests/it/broken_pipe.rs`——啟動前關閉讀端，`-p` text／json／stream-json、`plugin list`、`--version` 皆 exit 0 且 stderr 無 `panicked`；端點錯誤時結束碼仍非 0；stderr 關閉不 panic。
**大小：** 實作約 60 行，測試約 80 行。**交 pm 登錄新缺陷。**

### 2. SA-220 派工規格

行號以 main `d32c237c3` 為準。只讀碼，未執行。路徑省略 `oh-my-moda/crates/`，`cli`＝`oh-my-moda-cli`，`agent`＝`oh-my-moda-agent`。
**注意：** `session list` 要保留 `load_settings`（REQ-176 清理由 `setup.rs:244` 觸發，`sa197_scratchpad_lifecycle.rs:125`、`session_retention_startup.rs:55` 靠它）。`SA-062.sh` 不必改。

**步驟**
1. `cli/src/commands/session/mod.rs:1-89`：`SessionCommands`（clap）移到此檔，字母序 Attach、Create、Kill、List、Logs、Respawn、RespawnOne、Rm、Stop（FR-01），doc 註明「Same as `ommd <cmd>`」。`Respawn { #[arg(long, conflicts_with="id")] all, id: Option<String> }`（FR-07／AC-06）。`Create`、`RespawnOne` 設 `hide = true, disable_help_flag = true`，各收 `trailing_var_arg + allow_hyphen_values` 的 `Vec<String>`（FR-12／AC-07、08、10；clap 行為靠測試確認）。
2. 同檔 `run`（:14-89）改同步 `run(cmd, args)`：attach、logs、stop、kill、rm、respawn 各呼叫 `commands::{…}::run`（FR-03～07、10）；刪掉 Agent、模型、`SessionManager` 建構（FR-11）。
3. `session/list.rs`：照現行參數 `load_settings(..., false)` → `background::run(BackgroundCommands::Agents)` → 印已儲存對話；`render_list` 改 `render_stored`（FR-02／AC-01）。
4. 新增 `session/removed.rs`：`run(name, replacement) -> !`，stderr 印 FR-12 原文，exit 2。
5. 刪除 `session/{attach,create,kill,logs,respawn,respawn_one,rm,stop}.rs`。
6. `cli/src/commands/dispatch.rs:39-41` 改 `commands::session::run(session_cmd, args)`；`main.rs:4` 改 `use commands::session::SessionCommands;`。
7. `cli/src/setup/proxy_check.rs`：:88 旁加 `Commands::Session(c) => matches!(c, SessionCommands::Respawn { .. })`，刪 :121 的 `| Commands::Session(_)`（FR-10）。
8. 刪除 `agent/src/session.rs`（371 行）與 `agent/src/lib.rs:52`（使用者只有上述 CLI 檔與自身測試）。
9. `module_lint.py --write-baseline` 下修 `scripts/module-baseline.json:19`。

**測試**
- 刪 `agent/tests/it/session_manager.rs`（`main.rs:49`）；`session/list/tests.rs` 改 `render_stored_*`；`cli/tests/it/session.rs` 只留 `d008_print_session_listed_and_resumable_by_id`。
- 新增 `cli/tests/it/sa220_session.rs`（`#![cfg(unix)]`，`main.rs:358` `mod sa202;` 後登記；用 `d114_support::Sandbox`，`OMMD_TMPDIR` 設沙盒內）：`ac01` 背景段在 `Stored sessions:` 前；`ac02` PTY attach 與頂層一致；`ac03` logs 同輸出且 pid 存活；`ac04` stop、kill 後 pid 消失；`ac05` rm 刪紀錄保留對話、dirty worktree 拒絕同 `rm`；`ac06` respawn 換 pid、`--all` 只重啟 running、`--all <id>` rc=2；`ac07_ac08` 移除指令 rc=2、stdout 空、紀錄不變；`ac09` 六個子命令對 `zzz` 的 stderr 同頂層、code 1；`ac10` help 列七個、無 `create`／`respawn-one`；代理設定無效時 `session respawn` 同頂層且舊 pid 存活。

**其他**
- qa：`tests/acceptance/SA-220.sh` 整支改寫（比照 `SA-062.sh`，改用 `--bg`）；`D-008.sh`、`SA-176.sh` 回歸一次。
- 文件：`docs/usage.md` 無 `ommd session` 用法；移除指令寫在 PR 說明，由 pm 記 changelog；REQ-219 相容性段過期交 sa，不擋單。
- PR 說明首行 `**大量刪除：**` 並列出刪除的測試（不是純搬移）。
- 驗收：AC-219-01～10、CI 全綠（含 `sa197_*`、`session_retention_startup`、`d008_*`）、module_lint。
- 大小 M：cli 增約 110 刪 250、agent 刪約 500、測試增約 250。
- **互斥：** SA-301（`ommd rm` 新選項，不要並行，後做者同步到 `session rm`）。PR #1108、#1107、#1106、#1097 只在 `tests/it/main.rs`／`main.rs` 有小衝突。D-072 只呼叫不互斥。

### 3. SA-083 拆單

拆 3 張依序合入：**083a（本機端到端）→ 083b（remove）→ 083c（git 來源）**。代號是提議，尚未登錄。全部為讀碼結論，未執行。
**共同前置：** SA-063（`SA-063-swe-20262788`）與 D-312（停放中，`D-312-swe-20262607`）先合入（三者都改 `install.rs`／`uninstall.rs`）；下方設計第 1～4 項由 architect 定案。

| PR | 範圍（FR-063／AC-063） | 主要檔案（`cli/src/commands/plugin/`） | 合入後行為 | 預估（實作／測試） |
|---|---|---|---|---|
| 083a | FR 09(a)(b)、10、11、12(`list`)、13(本機)、14～18、NFR 05／06；AC 06、07、08、09(本機、格式錯誤)、10(本機)、12、14 | 新 `marketplace/{mod,add,list,source,manifest,store}.rs`、`install/from_marketplace.rs`；改 `args/marketplace.rs`、`install.rs`（392 行，新邏輯放新檔）、`install/known_marketplace.rs`、`docs/usage.md` | 本機來源可 add／list／install；找不到、同名異源、物件型 `source` exit 1 且不寫登錄檔；`search`／`info` 移除；git 來源回「尚未支援」exit 1 | 400～500／300 |
| 083b | FR-12 `remove`；AC-13 | 新 `marketplace/remove.rs`；`uninstall.rs` 移除邏輯抽成可重用函式 | 移除註冊與由它安裝的外掛並列名；使用者目錄不動 | 100～150／100 |
| 083c | FR 09(c)(d)、13(git 快取與 symlink)、10／12 git 部分；AC 09、10 git 部分、11 | 新 `marketplace/git.rs`；改 `source.rs`、`add.rs`、`remove.rs`、`from_marketplace.rs`、`install/git_source.rs`、`install/git_install.rs` | 四種來源可用；離線時已安裝外掛照載；訊息不顯示帳密 | 200～300／200 |

- 測試：`tests/it/sa083_marketplace_{local,remove,git}.rs`（git 用本機 HTTP git）。083a 驗 `~/.claude/settings.json` 不變、失敗時登錄檔逐位元組不變。
- 083a 要改的既有測試：`d093_plugin_install_marketplace_found`、`sa130_plugin_install_json`、`d329_damaged_registry.rs:109-151`、`d266_plugin_output.rs:116`。
- 083c 現況缺口：`git_source.rs:35-55` 不支援任意 `user@host:path` 與 `#ref`；`git_install.rs:94` 只 clone 預設分支。
- **互斥：** 三張彼此互斥（共用 `marketplace/mod.rs`）；與 SA-063、D-312、SA-134／SA-304（`install.rs`）互斥；SA-384 視載入端設計；SA-164、SA-324、SA-387、SA-379 排在後面。

**需跨模組設計（交 architect）**（路徑省略 `oh-my-moda/crates/`）
1. 安裝紀錄識別：`plugin/state.rs:8-22` 只有扁平 `name`／`source`，`install.rs:363-382` 無 `@` 時填 `default`（與合法 marketplace 名相撞）。要否加 `marketplace` 欄、舊紀錄相容、B 階段同名並存。
2. 載入端辨識 `name@marketplace`：`cli/src/session_plugins.rs:59-80`、`agent/src/plugin/loading.rs:117,164` 用裸名。技能前綴與資料目錄 id 是否納入；與 SA-384 命名一致性。
3. 受管理目錄佈局：`install/git_install.rs:73,83-88`、`agent/src/plugin.rs:40-42`。clone 與快取路徑、版本分層、卸載是否清快取、本機來源的 `path`。
4. marketplace 註冊格式與模組歸屬：`install/known_marketplace.rs:14-44` 只讀 `directory`／`file`；`oh-my-moda-config` 沒有 `extraKnownMarketplaces`。需保序（FR-063-14）、保留其他鍵、壞檔處理、與 `validate` 是否共用解析。
5. 單一來源檢查點（FR-063-18）：managed 層只併入 `pluginRedirects`（`config/src/settings/merge.rs:96`）；載入端有三處（`interactive.rs:132`、`commands/default.rs:197`、`remote_control/host_tools.rs:62`）。函式簽章與所在 crate。
6. `pluginRedirects` 的鍵：`settings/plugin_redirects.rs:7-20` 範例是 `x@corp-marketplace`，`state.rs:37-70` 以裸名比對。比對鍵、目標是否經 marketplace 安裝。
7. 專案層忽略並警告（FR-063-11）：由哪層發出、「使用者層」是否含 `$OMMD_SETTINGS_FILE` 與 `~/.claude/settings.json`。

### 4. 轉發事件的 `message.model` 為空字串

**根因：** `agent/src/loop_/events.rs:46` 寫 `self.event_model.clone().unwrap_or_default()`；`event_model` 只有主對話設定（`cli/src/commands/default.rs:410`）。子代理的兩個建立點（`tool/agent.rs` `build_exec_subagent`、`agent.rs` `build_exec_agent`）沒設，所以是 `""`。與 D-074（送出請求的模型名為空）是兩件事。
**修法：** `events.rs:46` 改為 `event_model` 沒有值時用該 loop 自己的模型名（`primary_model_name()`）。一處即涵蓋兩條路徑，子代理指定別的模型時回報子代理實際的模型。不要改成在子代理設 `event_model`：該欄位另被 `interrupted.rs:39` 當旗標用。
**測試：** `cli/tests/it/sa039_forward_subagent_text.rs` 加斷言：轉發事件 `message.model` 等於子代理模型；子代理指定不同模型的案例各一。
**大小：** 實作 1～3 行、測試約 20 行。`primary_model_name()` 在發生 fallback 後回報哪個模型未查證。**交 pm 登錄（Low）。**

### 5. 近三日（12-28 起）main CI 失敗

main 上失敗的 run 共 23 次。最後成功 `f6b02cfa8`，其後 `dd5f92ae3f4c` 失敗（該區間只有交接單提交）。各單 Reply 中只有 `dd5f92ae3f4c` 是空的；另有數張以「偶發」結案而沒查原因，一併重查。

**已修好或已涵蓋**

| 失敗 | run（commit） | 對應 |
|---|---|---|
| sa347 `compact_then_next_request…` | 52905410354、52891607318（`2b7a5843`、`3750c3a9`） | D-327（PR #1114） |
| d235 `l11_parallel_sessions…` | 52599606002（`d380a2b6`） | D-261 |
| 編譯錯誤 `missing field agent_provider` | 9 次（`f7311af4`～`933c331e`，含 `1eb44477`、`39782aaf`） | PR #1063 修正，main 已轉綠 |
| d145 `respawn_reapplies…` | 52730194750（`9e4dc2e2`） | D-333（PR #1045，`50c587737`） |
| d311 `resume_by_id…` | 52514713227（`e020de5f`） | `c21945137` |
| d151 `ac299_14…` | 52375548338（`9e674546`） | `060b26eaa`（D-306） |
| d207 `n4_approval…` | 52564841560（`f949a93c`） | `b67c2a4da`（SA-336） |
| release-bin 下載 action 失敗 | 52351092902（`33d53412`） | GitHub 下載失敗，非程式問題，不需修 |

D-340、D-342 在 main 的失敗 run 中沒有出現。

**還沒修（只需改測試，除 boot1 未定）**

| 失敗 | 根因與修法 | 確定度 |
|---|---|---|
| d202 `long_and_unsafe_contexts`（52685381722） | `d202_pre_tool_context.rs:141` 的 `!text.contains("yy")` 命中暫存目錄名（panic 內容的路徑為 `ommd-d196-dYeyy7`）。改比對 `"y".repeat(10)`。與 D-327 同類 | 已確認（訊息與程式） |
| req285 `ac08_ctrl_c_twice…`（52933400799、52475827312，兩次） | `req285_input_echo.rs:73-74` 畫面出現 `EXITED` 後立刻讀 `pipe-pane` 輸出檔，`cat >> file` 是非同步的。改為等到檔案含 `ESC[?2004l`（有期限）。`req285_ac14_exit.rs` 讀同一種檔，一起改 | 讀碼推定，未重現 |
| req285 `ac14_big_then_small_sigterm`（52617528154） | 畫面停在 `❯ go`、沒送出請求。`resize` 後的等待條件（9 列且無 `shift+tab`）可能在 ommd 處理 SIGWINCH 前就成立，按鍵打在舊模式。應改等逐行模式才有的輸出 | 推定 |
| boot1 `positional_prompt…`（52978702811，即 `dd5f92ae` 單） | 預期 1 個 `/v1/messages`，收到 2 個。第二個請求的內容 CI 沒印，**根因未查明**。下一步：`boot1_default_interactive.rs:200` 的斷言訊息印出全部 body（只改測試），下次失敗即可判定是重試還是背景請求 | 未查明 |

**建議：** d202、ac08 併一張「只改測試」單；ac14、boot1 加診斷訊息併入同一張。`MAIN-CI-fail-dd5f92ae3f4c-triage.md` 以本表為準（不需 revert）。

### 交 pm 登錄的新缺陷

1. 讀端提早關閉時 ommd panic、exit 101（第 1 項）。
2. 轉發事件 `message.model` 為空字串（第 4 項，Low）。
3. 不穩定測試：d202、req285 ac08／ac14、boot1（第 5 項）。

### 裁決（triage，2026-12-31，推進器重推時補記）

**本單只查因，五項已完成，lead 已全部採用；triage 不另派。** 派工由 lead 依下列規格排程。

| 項目 | backlog | 可派工規格 |
|---|---|---|
| 1. 讀端關閉 panic | D-350（`Pending`） | `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next-20261231-triage.md` 第 2 項 |
| 2. SA-220 | SA-220（`Redo`） | 本檔第 2 項 |
| 3. SA-083 | SA-083（`Redo`） | 本檔第 3 項；跨模組設計由 lead 交 architect |
| 4. `message.model` | D-351（`Pending`） | `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next-20261231-triage.md` 第 3 項 |
| 5. CI 失敗與不穩定測試 | D-352（`Pending`） | 同上第 3 項 |

**第 5 項更正：** 上表 `ac14_big_then_small_sigterm` 的「推定」作廢。它就是 D-325（產品缺陷，PR #1017 已修正，失敗的 commit 不含該修正），不需改測試。
