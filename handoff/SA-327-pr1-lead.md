**Task ID:** SA-327（PR 1）
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，沒有前置，一張 PR、兩個 commit

# 讀取工具移到阻塞執行緒、中斷紀錄改為逐一呼叫

## 正本

1. 設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-326/design.md` 的 §2、§5.1、§5.5、§6、§7。
2. 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-300。

本 PR 不啟用並行，工具的執行順序與畫面都不變。

## 步驟（每個 commit 完成後停下，等 lead 審查）

1. `read`、`glob`、`grep` 移到阻塞執行緒（新檔 `agent/src/tool/blocking.rs`）。
   - **必須帶入 `read_fence` 的圍欄與 `output_limit` 的上限。** `read_fence::allows` 在沒有範圍時一律放行，漏帶就會列出圍欄外的檔案。
   - 呼叫端若還有其他以執行緒或 `task_local` 傳遞的狀態（例如 `exec_cwd`、沙箱、受限模式），逐一核對並寫進 Reply。
   - 工作 panic 時回傳工具錯誤，不結束行程；錯誤文字不可帶出檔案內容。
2. 中斷紀錄改為逐一呼叫（`history/live_turn.rs`）。

## 必過測試

設計 §7 標為 PR 1 的四項：`fence_applies_in_the_blocking_thread`、`long_read_is_still_saved`、`escape_stops_a_search`、`interrupted_batch_keeps_finished_results`，對照欄都要寫。`read`、`glob`、`grep` 三個工具都要有圍欄測試，並確認拿掉帶入圍欄的那一行時會失敗。

## 共同要求

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-327:` 開頭。
- 測試以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test …` 在 GitHub Actions 執行，項數要大於 0；本機不跑 `cargo test`、`cargo build`。一律用隔離 HOME 與假憑證。
- SA-050 第 2 批也改 `read_fence` 附近；派工時若它還沒合入，先向 lead 確認。
- 做法記在 `<wt>/docs/notes/swe/SA-327.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。
- commit 與實際輸出寫進 Reply 之後（`###` 標題），再通知 lead。

## Reply

### lead 稽核（2027-01-01）

未派。無前置，排在 High 缺陷之後，swe 名額空出即派。

**Done：**（lead 2027-01-01）已派 swe-20262907：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-swe-20262907.md`。High 的 D-412、SA-189、SA-417 仍卡前置。
