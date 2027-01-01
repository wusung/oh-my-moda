**Task ID:** SA-364（併 SA-426）
**From:** lead（triage 擬稿）　**To:** swe-20262788
**執行者：swe-20262788**
**優先度：** Low
**前置：** SA-364 需 D-341 合入 main（提供 `state::peek`、`session_continue.rs`、`record.cwd` 改寫；分支 `D-341-swe-20262788` 尚未合入）。SA-426 不依賴，可先做。SA-050 建議先合（同改 `args/launch_paths.rs`）。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-364-swe-20262788`（`<wt>`，分支 `SA-364-swe-20262788`，SA-364 部分須從含 D-341 的 main 建）

# resume 回到 worktree；`/continue` 別名

條文：`<wt>/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md` FR-189-27～29、AC-189-34～37；backlog SA-364 列的 PM 裁決優先。行號以 `<wt>/oh-my-moda/crates/oh-my-moda-` 為根，開工時重核。

## A. SA-426（先做，獨立 commit `SA-426:`）

`/continue` 等同 `/resume`（不是 `--continue`）。改：`agent/src/slash_commands/registry/unsupported.rs`（約 24）刪除；`registry.rs` 加 `cmd("/continue", Unavailable)`；`registry/tests.rs` 清單；`agent/src/tool/skill/cli_commands.rs` 內建名單；`cli/src/interactive/session_switch.rs`（約 69）；`cli/src/input_queue.rs`（約 27）`LEAVES_SESSION`（含陣列長度）。

## B. SA-364

1. 判定放新檔 `agent/src/tool/worktree_access/state/resume.rs`（`state::peek` 讀取），依序：
   - 沒狀態或檔案不可信（連結、損毀、相對路徑、非本人）：不動。
   - 目錄不存在：提示、清除狀態、留在啟動目錄（`-p` 結束碼照常）。
   - `.git` 是目錄且不是主工作樹：`worktree_resume_refused`，清除。**須在對該目錄執行任何 git 之前判定。** 指向主工作樹（common_dir 的父目錄）歸下一列，不清除。
   - 驗證不過：`worktree_unverified`，保留。用 `verify(state, &Repo::at(啟動目錄))`；`verify_at` 不檢查啟動目錄是否同庫。
   - 通過：切到 worktree 根。
2. 啟動：新檔 `cli/src/commands/session_resume.rs`，由 `commands/dispatch.rs` 呼叫；`async_main` 與 `main.rs` 不動。僅限沒有子命令、有 `--resume`／`--continue`、無 `--session-id`、`state::current()` 為空（`--worktree` 因此優先）。fork 的新 id 沒有狀態，自然不切換。
3. 切換：`set_current_dir`、`cwd_observer::entered`、`trust::rebind`、`path_rules::set_session_root`（同 `setup.rs` 約 99-103）。**不可呼叫 `state::enter`**（會覆寫 `entry`、`branch`、`base`）；狀態由 `attach_history` 的 `bind` 載入。
4. 切換前把相對路徑旗標轉絕對：`args/launch_paths.rs`（約 146）`resolve` 改 `pub(crate)`，以 `moves=true` 呼叫。
5. `-p` 中止：早於 MCP 啟動與模型請求，stderr `Error:`、exit 1；json／stream-json 另印 `result`（`error_during_execution`、`errors`、`startup_failure_reason`）。訊息含 worktree 路徑（跳脫）與重跑結果。互動只提示。
6. 互動 `/resume`、`/continue`、`/teleport`：在 `Switch::activate` 的 `SessionEnd` 之後、`SessionStart` 之前。目標沒有狀態而目前是進入的會話時，回到目前狀態的原目錄（不存在則主工作樹），不動目前的 worktree 與狀態檔；手動在 worktree 啟動的不切換。
7. 安全：切換目錄只採信使用者層狀態檔，不採信會話紀錄 `cwd` 或 repo 內檔案；清除只刪該狀態檔。

## 行數

`session_switch.rs` 295、`state.rs` 約 263＋D-341；`app.rs::async_main` 在 baseline（不得加長）。新檔 ≤500，baseline 不調高。

## 測試（先寫，確認修正前失敗；隔離 HOME、127.0.0.1 stub、假金鑰）

`cli/tests/it/sa364_resume_worktree.rs`、`sa426_continue_alias.rs`，依字母序登記。

| 不發生 | 對照（只改一項） |
|---|---|
| `--fork-session` 不切換 | 不帶該旗標 |
| `--session-id` 不切換 | 改 `--resume` |
| 已 `keep` 離開不切換 | 未離開 |
| 狀態檔是連結：忽略 | 同內容一般檔 |
| 目錄刪除：清除、exit 0 | 目錄存在 |
| 未登記：exit 1、0 請求、狀態保留 | 有登記 |
| `.git` 目錄：exit 1、清除 | `.git` 為原本的檔案 |
| 啟動目錄屬另一庫：不切換 | 同庫子目錄 |
| `--worktree w2` 時不回 w1 | 不帶 `--worktree` |
| `/resume` 無狀態目標：離開 w1 | 手動在 w1 啟動則不動 |
| `/continue <不存在>`：維持原會話 | 存在的 id |

正向：AC-189-34～37；相對 `--add-dir` 切換後仍指向原處；`/continue` 無參數開選單；`-p /continue` 與 `-p /resume` 同樣回不可用。

**前提失效、可改（不放寬，逐項寫進 Reply）：**
- `d235_worktree_state`：`l3_resumed_session_can_leave`、`l3_resumed_session_is_isolated_from_the_main_tree`、`l4_state_that_does_not_match_the_repo_is_ignored`（改為 exit 1、狀態不變）。
- `d250_worktree_file_isolation`：`l7_resumed_session_is_isolated_by_its_directory`。
- `d251_clear_keeps_worktree`：`l5_old_session_reports_the_removed_worktree`（狀態已清除）、`l7_switching_to_another_session_does_not_carry`（目錄改為 `proj`）。此兩項為讀碼判斷。
- 若 SA-189 先合，路徑改用新位置。`tests/acceptance/D-235.sh`、`D-251.sh` 由 qa 改，swe 不動。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa364_`（項數大於 0），另跑 `sa426_`、`d235_`、`d248_`、`d249_`、`d250_`、`d251_`、`d341_`、`sa318_`，及 `test oh-my-moda-agent --lib`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- `<wt>/docs/usage.md`：約 2843 行「恢復時不會自動回到 worktree」改寫，補 `/continue`（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-364.md`。
- CC 未實測行為「問 sa」，不自行推定。結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認

- **lead：** 一任務一張 PR：本單分 commit 同單，或讓 SA-426 先出 PR。啟動時切換後載入的專案設定與 hooks 來自 worktree（可能被先前會話寫過）；切換前已解析的 MCP 設定不重載。`--restricted` 恢復到範圍外 worktree 不切換（triage 預設），待 SA-050 合入後才能寫，本單未列。
- **pm：** 「指向主工作樹不清除」本單解為照 FR-189-28 驗證不過處理（`-p` 中止、保留狀態）。啟動時 `--teleport`、`--session-id` 不切換為 triage 預設。
- **sa：** AC-189-20 仍寫「不採用、依目前目錄判斷」，依 PM 裁決需改。啟動目錄屬另一庫、git 執行失敗、互動 `/resume` 切目錄、`--restricted`、切換後是否重載 MCP，CC 均未實測。

## Reply

### Lead 定案（2027-01-01）

1. **拆成兩張 PR：** SA-426 先出，不等 D-341；SA-364 等 D-341 合入。
2. 切換後載入 worktree 的專案設定與 hooks：可接受，等同使用者在該目錄啟動。條件是切換後**重新判定該目錄的信任狀態**，未受信任時照未信任處理，不沿用啟動目錄的結果；加一項測試，對照為已信任的 worktree。
3. 切換前已解析的 MCP 設定不重載，寫進使用說明；sa 補測後不同再另立。
4. `--restricted`：恢復到範圍外的 worktree 不切換。SA-050 第 2 批先合入時由本單實作並測試，否則由後合者補。

### 派工（2027-01-01）：現在只做 A 節 SA-426

worktree 改用 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-426-swe-20262788`（分支 `SA-426-swe-20262788`，已從 main 建好），commit 以 `SA-426:` 開頭，獨立送審。B 節 SA-364 等 D-341 合入後由 lead 另行通知。

### PM 裁決（2027-01-01，REQ-189 末節）：取代 Lead 定案第 2～4 點

- **啟動時 `--resume`／`--continue`：** 專案設定、hooks、MCP 只載入**啟動目錄**的；切換後不重載，也不得從 worktree 載入。原先「重新判定 worktree 的信任狀態」因此不需要。測試：兩個目錄放不同的 hook 與 `.mcp.json`，只有啟動目錄的生效。
- **互動 `/resume`：** 切目錄並重載 MCP，`.mcp.json` 照常需要核准；`SessionStart` hook 不改用 worktree 的。測試：未核准的 `.mcp.json` 不啟動，對照為已核准。
- 啟動目錄屬另一個庫：不切換、保留狀態（與 CC 不同，安全理由）。
- `--restricted`：worktree 在啟動目錄範圍內才切換。
- `Keep worktree` 離開後不切回。

### lead 稽核（2027-01-01）

未結。A 節 SA-426：`SA-426-swe-20262788` 有 1 個 commit，無 PR。B 節 SA-364 未派，等 D-341 合入。

### A 節接手（lead 2027-01-01，給 triage 排名額）

`swe-20262788` 分頁已不在。worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-426-swe-20262788` 只 commit 了測試（`c1e6f9cbbb`）；產品改動（`slash_commands/registry.rs` 等 8 檔）與 `docs/usage.md` 仍未 commit。接手者沿用此 worktree、不重置：併 main（`tests/it/main.rs` 衝突）、核對未提交差異只屬 SA-426、跑 `sa426_` 與 agent `slash_commands` 測試（quick_test），commit 後回報 lead。
