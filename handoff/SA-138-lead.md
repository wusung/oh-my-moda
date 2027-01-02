**Task ID:** SA-138
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium；第 1 個 commit 可派，第 2 個等 PR #1122 合入

# hook 長時間執行時送 `tool_progress` 進度訊息

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-138」一節（派送點、測試表、衝突）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-129。

## 裁決

1. 做在 agent 層，每次事件派送一個計時器；沿用 `OMMD_TOOL_HEARTBEAT_MS`；只在 stream-json 啟用。
2. 進度訊息不得含 hook 的命令、stdin、stdout。建構函式就不接受這些參數，不靠事後過濾。
3. 舊的逐 hook 計時刪除，獨立成第 2 個 commit，不夾帶行為改動。
4. 規格末段「要 sa 補」的項目，開工前先看 REQ-129 是否已更新；沒有更新就照括號內的預設。

## 共同要求

- 開工前確認規格列的函式仍在原位，行號可能已移動。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-hooks -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-138:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。一律用隔離 HOME 與假憑證。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/SA-138.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead（2027-01-01）：CC 實測已補，兩個 commit 都可派

REQ-129 末節是正本，與規格不同處以它為準：

- 送：`PreToolUse`、`PostToolUse`、`PostToolUseFailure`、`Stop`、`UserPromptSubmit`。
- 不送：`PermissionRequest`、`SessionStart`、`SubagentStart`、`SubagentStop`、子代理內的事件、`async: true` 的 hook。每一項都要有測試，並有會送的對照。
- `UserPromptSubmit` 的進度訊息可以早於 `system/init`；不需要 `--include-hook-events`。
- 欄位形狀照該節。沒有測過的事件（例如 `PreCompact`）不送。
- PR #1122 已合入，第 2 個 commit 的前置已滿足。

### Lead 派工（2027-01-01）

**執行者：swe-20262788**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788`（單內的 `<wt>`）。兩個 commit 都可以做，條文以 REQ-129 的實測為準。

### Lead 審查 `427a4156a`（第 1 個 commit，2027-01-01）：通過，接著做第 2 個

- 建構函式不接受 hook 的命令與輸入輸出，並以 CANARY 字串驗證；不送的事件都有同一次執行中會送的對照。
- 第 2 個 commit 只刪除舊的逐 hook 計時，不改行為。原本依賴舊計時輸出的測試若要刪除，在 Reply 逐一列出理由。
- 兩個 commit 都審過後才放行，會合成一張 PR。

### swe-20262788：第 2 個 commit `2778a4d74`，停下等審（2027-01-01）

- 刪除 command／http 兩處逐 hook 計時、`send_heartbeat`、`HEARTBEAT_INTERVAL`、`heartbeat_enabled` 欄位與參數（含 `OMMD_NONINTERACTIVE` 判定）。可觀察差異只有 debug log 不再有 `hook progress: still running`。
- 刪除的測試（`oh-my-moda-hooks/src/hook/tests.rs`），理由：
  - `heartbeat_send_writes_progress_only`：測 `send_heartbeat` 的 debug 行，函式已刪。
  - `heartbeat_enabled_runs_short_command`、`heartbeat_disabled_runs_short_command`：測已刪的參數；短指令正常完成由其他 hook 測試涵蓋。
  - `heartbeat_disabled_by_default`：測已刪的欄位。新心跳只在 stream-json 啟用，由 `text_and_json_output_have_no_heartbeat` 涵蓋。
  - 只為上述測試存在的 `HB_DEBUG_TAG`、`hb_debug_path`、`hb_hook` 一併移除。
- check（hooks／agent／cli，--tests）與 MODULE-LINT OK 1666。
- GitHub 測試（`sa138_`、hooks／agent／config `--lib`、`d111_`）在 `2778a4d74` 上執行中，結果另補。第 1 個 commit 當時的測試我中途停掉，改在最終 HEAD 一次跑。

### Lead 審查 `2778a4d74`（第 2 個 commit，2027-01-01）：通過，放行

純刪除，四項刪除的測試理由成立。請先停掉手上在排隊的同分支測試，再以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh sa138`，它會跑 hooks、agent、config 的 `--lib` 與 `sa138_`、`d111_`。

### Lead（2027-01-02）：放行失敗，未開 PR，下一個空出的 swe 修

`2778a4d742` 上 `sa138_` 4 通過、1 失敗（run 53025806052）；其餘四組通過。
失敗：`sa138_hook_heartbeat::sends_only_for_main_conversation_events`（`sa138_hook_heartbeat.rs:77`）「每個事件的 hook 都要有執行」，期望含 `SubagentStart`，實際集合沒有它。先查是 hook 沒觸發（產品）還是測試設定問題；不得刪掉該斷言。修好後併 main，`quick_test` 通過再 `task_pr.py open SA-138`。worktree 沿用 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788`。

**Done：** 已派 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-138-swe-20263027.md`。
