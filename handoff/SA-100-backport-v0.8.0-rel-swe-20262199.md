**Task ID:** SA-100-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262199
**Assignee:** rel-swe-20262199
**Background:** v0.8.0-rc.16 的 6 個 backport 已能合併，但合併後 CI（run 51045014782，release/v0.8.0 @ 20e902363）lint 失敗，module_lint 4 項：`agent.rs 803 > 800`、`loop_.rs 1276 > 基準 1272`、`main.rs 249 > 基準 248`、`loop_.rs::run 147 > 基準 135`。各 backport 單獨都通過，疊加後才超標。根因分屬三個分支，由本單一次修完。
**Scope:** 只改下列三個 worktree，各在現有 HEAD 上加 commit，不改寫歷史、不合併 main、不拆檔重構。

A. **SA-180**（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-backport-v0.8.0`，HEAD f22e7939b）
   - 把 `scripts/module-baseline.json` 還原成 v0.8.0-rc.15 的內容。該分支把基準下修到單獨量測值（loop_.rs 1368→1272、run 206→135 等），使其他 backport 沒有空間。還原後 loop_.rs 1276、run 147 都在 rc.15 基準內。
   - 其他內容不動。

B. **SA-100**（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-100-backport-v0.8.0`，HEAD ade9999cf；來源 PR #536＝main 01285a914）：移除夾帶的非 SA-100 內容。
   - `slash_commands/login.rs`、`slash_commands/logout.rs` 及其 tests、`slash_commands.rs` 的 `pub mod login/logout`：屬 SA-221 Redo，出版計畫已略過，而且沒有任何呼叫端。
   - `agent.rs` 的 `plan_mode` 回寫、`slash_commands.rs` 的 `plan_mode` 回寫、`tool/exit_plan_mode.rs` 的改動、`tests/sa203_redo_plan_toggle.rs`：屬 SA-203 Redo。移除後 agent.rs 應回到 800 行。
   - `permission.rs`、`settings.rs`、`config/src/lib.rs`、`model_pricing*`：逐段判斷。`/usage`、`/cost`、`/usage-credits` 需要的保留，其餘還原成 rc.15。
   - 判準：每個保留的改動都要能對應到 `git diff 01285a914^1 01285a914` 或其編譯必要依賴；在 Reply 列出保留的依賴與理由。

C. **SA-111**（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-111-backport-v0.8.0`，HEAD 3c3218c58）
   - `main.rs` 多一行 `mod prompt_sigint;`（249 > 248），而 `lib.rs` 已有 `pub mod prompt_sigint;`。讓 main.rs 回到 ≤248 行且行為不變（例：改用 lib crate 的模組）。不得用刪空行、刪註解或把兩行併一行來湊數。
   - 注意 prompt_sigint 若有 static 狀態，不得變成 lib 與 bin 各一份而使 Ctrl-C 失效。
   - worktree 內未追蹤的 `handoff/SA-111-backport-v0.8.0-rel-swe-20262166.md` 是舊交接單，不要刪也不要 commit。

**Acceptance Criteria:**
- 三個分支各自 `cargo check --workspace --tests` 通過、測試 0 failure。
- `git diff --name-only v0.8.0-rc.15 HEAD -- scripts .github` 三個分支都是空的。
- 疊加驗證：在暫時 worktree 從 v0.8.0-rc.15 依序 merge SA-102、SA-110、SA-100、SA-111、SA-180 五個 backport 分支（D-060 由別人在修，不含），無衝突，且 `python3 -I scripts/py/module_lint.py --base v0.8.0-rc.15` 為 `MODULE-LINT OK`。
**Artifact Location:** 三個分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：三個 worktree 各跑 `git -C <worktree> status --short && git -C <worktree> log --oneline -1`，確認 HEAD 如上。
2. 依 A、B、C 修改並各自 commit（訊息含各自 Task ID）。先做 A（最快）。
3. Bash：各 worktree 的 `oh-my-moda/` 內跑 `cargo check --workspace --tests`，再跑 `cargo nextest run --workspace --no-fail-fast`（沒有 nextest 就用 `cargo test --workspace --no-fail-fast`）；執行前以 `env -u` 清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`。同時最多 1 個 cargo（另一個名額給 rel-swe-20262203）。A 只改基準檔，不必重跑 cargo test。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add --detach /home/ubuntu/Workspace/oh-my-moda-wt/verify-rc16-20262199 v0.8.0-rc.15`，在其中做疊加驗證，完成後移除這個暫時 worktree。
5. 在本單 `## Reply` 貼三個 commit、各測試 Summary 行、疊加驗證輸出、B 的保留清單。
**Notes:** 完成後由 rel-triage 核對並 `--seal`，不要自行 seal、不開 PR、不 forward-merge。不要載入任何 skill（例外：oh-my-moda-workflow）；所有指令用 Bash tool 實際執行。

## Reply

**From:** rel-swe-20262199　**狀態：** 完成，三個分支可核對並 seal（2026-12-22）

**Commit（各加 1 個，未改寫歷史）：**
| 分支 | 新 HEAD | 內容 |
|---|---|---|
| SA-180-backport-v0.8.0 | `7500d6115` | module-baseline.json 還原為 rc.15 |
| SA-100-backport-v0.8.0 | `066f935ed` | 移除 SA-221／SA-203 夾帶內容；還原 `-p --bg` 登記；清除筆記衝突標記 |
| SA-111-backport-v0.8.0 | `c698222d7` | 移除重複的頂層 prompt_sigint |

三個分支 `git diff --name-only v0.8.0-rc.15 HEAD -- scripts .github` 皆為空。

**測試（已清除 ANTHROPIC_*／OMMD_*／CLAUDE*；機器沒有 nextest，用 `cargo test --workspace --no-fail-fast`）：**
```
SA-100  cargo check exit 0；cargo test exit 0    105 groups passed=1363 failed=0 ignored=1
SA-111  cargo check exit 0；cargo test 第 3 次 exit 0  106 groups passed=1397 failed=0 ignored=1
SA-180  只改基準檔，依單未跑 cargo；MODULE-LINT OK 343
```
SA-111 第 1、2 次各有同樣 2 個失敗（passed=1395）：`d018_echo_restored_after_session_exit`、`d018_pretyped_input_not_double_echoed`。第 2 次與我自己的壓力測試同時跑，不作為驗收依據。

**疊加驗證（rc.15 → SA-102 → SA-110 → SA-100 → SA-111 → SA-180；不含 D-060）：**
```
SA-102 rc=0 30b598163 0 conflicts
SA-110 rc=0 cb1d4cae6 0 conflicts
SA-100 rc=0 066f935ed 0 conflicts
SA-111 rc=0 c698222d7 0 conflicts
SA-180 rc=0 7500d6115 0 conflicts
MODULE-LINT OK 361（loop_.rs 1264、loop_.rs::run 135；無 VIOLATION）
cargo check --workspace --tests  exit 0
```
疊加結果只跑 check，未跑 cargo test。暫時 worktree 已移除。

**B 保留清單（對 rc.15 的差異）：**
- 對應 PR #536：`agent/src/commands/{mod,usage,usage/tests}.rs`、agent `lib.rs` 的 `pub mod commands`、`loop_/mcp_alias.rs` 與 `loop_.rs` 接線、`slash_commands.rs` 的 `/usage` `/cost` `/usage-credits` 與 `session_id`、`default.rs` 的 `intercept_print_usage`、`interactive.rs`／`remote_control.rs` 的建構參數、autocompact 測試的環境變數清除、筆記。
- 編譯必要依賴（不在 #536，來自 `507d9757c` SA-100 Redo）：`config/src/model_pricing.rs`＋tests 與 config `lib.rs` 的 `pub mod model_pricing`。`commands/usage.rs` 與 `/usage` 直接使用。
- `intercept_print_usage` 與 #536 簽名不同：本線 `commands::usage::run` 是同步且不收 session，沿用原 backport 的改寫。
- 還原 rc.15：`agent.rs`（800 行）、`permission.rs`、`settings.rs`（plansDirectory 鍵名）、`exit_plan_mode.rs`、`loop_.rs` 的 3 處 plan mode 改動。
- 刪除：login／logout 及 tests、`sa203_redo_plan_toggle.rs`、重複的 `oh-my-moda/docs/notes/swe/SA-100.md`（#536 沒有此檔；內容與 docs/notes 版重複）。

**單上沒列、一併修正：** 原 backport 的 `default.rs` 刪掉了 `register_background_session`（#536 沒有此刪除），會使 `-p --bg` 不再登記背景 session；已還原。

**C 做法：** rc.15 已有內容完全相同的 `src/interactive/prompt_sigint.rs`（SA-074），故刪除 SA-111 新增的頂層那份，改回用 rc.15 模組，沒有採用「改用 lib crate」的例子。main.rs、lib.rs 與 rc.15 相同；static 只有 bin 內一份。

**風險：d018 PTY 測試不穩定，release CI 可能偶發紅燈。** 單獨跑 SA-111 的 d018 6 次全過；加壓時 SA-111 44 輪失敗 4 輪，不含 SA-111 的 SA-100 分支 69 輪也失敗 2 輪，症狀相同（行程無輸出或卡住逾時），因此不是只有 SA-111 才會發生；樣本太小，不能排除 SA-111 使失敗率變高。根因未查明，可疑處：`tests/d018_input_echo.rs` 在多執行緒行程 `fork()` 後、`execve` 前配置記憶體，可能死結。本單未修。
