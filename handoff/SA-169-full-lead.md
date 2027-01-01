**Task ID:** SA-169
**From:** lead（rel-triage 代擬，2027-01-01）　**To:** swe（待 lead 指派）
**優先度：** Medium
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-169-<swe>`，分支 `SA-169-<swe>`，從**含 D-406** 的 main 開出（以下簡稱 `<wt>`）

# PreToolUse `defer` 完整版：暫停、持久化、恢復（照 CC）

## 前置（未滿足不得開工）

**D-406 合入 main。** 2027-01-01 核對 main `984bcb4c5`：未合入，分支 `D-406-swe-20262775`（`a84728e36`）。

## 正本

- 設計：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「第七批 2：SA-169 完整版改寫」整節（情境表、ommd 保留項、測試），**實作前全文讀完**。同檔「SA-169 定稿」：pm 三項照 CC，無待裁決。
- 檔案、模組上限與不變量：同檔前面的「SA-169：PreToolUse `defer`」節。**其中「只有明確 `allow` 才執行」、「換 cwd 拒絕」已取消**，以第七批 2 為準。
- 需求：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-169-deferred-tool-resume.md`。

## 不可做錯的六點

1. 恢復時以**目前**的設定、cwd、工具目錄重跑全部權限檢查與 deny；marker 的 `permissionMode` 不套用（FR-169-07）。
2. marker 與最後一則 assistant 呼叫的 id、名稱、參數須一致；執行前記 `claimed` 並 `sync_all`；恢復期間鎖 transcript。至多執行一次。
3. 寫 marker 不可用忽略錯誤的 `record_raw`。
4. 開檔時補假結果的邏輯要排除 pending 呼叫。
5. `defer` 被忽略（多工具、互動）時，另一 hook 的 `ask` 仍須詢問；`updatedInput` 不併入 `defer`（FR-169-11）。
6. debug log 不得含 prompt、憑證、`updatedInput`。

## main 核對（`984bcb4c5`；路徑根 `<wt>/oh-my-moda/crates/oh-my-moda-`）

| 位置 | 現況 |
|---|---|
| `agent/src/loop_/pre_tool_hook.rs`（227 行） | main 仍把 `Defer` 當沒有決定 |
| `hooks/src/hook/decision.rs:26,38,46,241` | `Defer` 列舉、合併順序、解析 |
| `agent/src/history.rs`（521 行）`:349` `open`、`:432` `record_raw` | 規格寫的 `:388` 已過期 |
| `config/src/settings_env/blocked.rs:31` | `CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME` 已禁止由 settings `env` 設定（FR-169-10 此部分已滿足） |
| `agent/src/agent.rs` | 800 行，不得增行；`default.rs::run`、`app.rs::async_main` 亦不可增 |

**D-406 分支實際範圍比規格寫的大：** 拒絕條件是 `-p`、遠端控制、或 stdin 不是終端機（`can_ignore_defer`），互動模式忽略並顯示通知。C2 取代拒絕分支時：

- 互動忽略與通知維持。
- 遠端控制與無終端機的互動執行，規格情境表沒有涵蓋：**維持 D-406 的拒絕**，不可改成放行；要改先回報 lead。
- `cli/tests/it/d406_defer_refused.rs` 的 `-p` 案例改寫為暫停行為，其餘保留。

## 四個 commit

C1 合併順序 → C2 持久化＋暫停（`stop_reason`、`deferred_tool_use`）→ C3 恢復 → C4 環境變數、互動提示、文件。**C2、C3 必須同版出。** 每個 commit 完成後停下等審查。

C4 文件：`docs/usage.md`（標「v0.12.0 起，尚未出版」）、`--help`（FR-169-07）；changelog 註明多工具 `defer` 被忽略，比 D-406 寬（bypass 下會執行）。

**未測**（照 REQ 文字做，在 Reply 列出）：`-p --continue`、恢復時 `updatedInput`、互動中 `/resume`。

**衝突：** PR #1131、D-405、SA-171、SA-138 改相鄰程式；開工時核對是否已合入。

## 步驟

1. 測試放 `cli/tests/it/sa169_defer.rs`（依字母序登記到 `main.rs`），情境表每列一例，加規格所列的對照（恢復前加 deny、改寫後命中 deny、換到有 deny 的 cwd、竄改 args、恢復兩次、兩行程併發、轉錄檔唯讀），每例只改一項。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-hooks -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `SA-169:` 開頭，只加明確檔案。
3. 做法記在 `<wt>/docs/notes/swe/SA-169.md`；hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead。

## 限制

本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa169_`（項數要大於 0），一律用隔離 HOME、127.0.0.1 stub 與假金鑰；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。

## Reply

### lead 稽核（2027-01-01）

未派。swe 名額空出後依本單前置派工。
