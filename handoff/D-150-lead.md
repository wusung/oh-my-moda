**Task ID:** D-150
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，排在目前所有 High 之後。只加測試，不改產品。

# 測試行程被強制終止後，不得留下 `ommd`

## 背景

`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-150.md` 只缺 1b。qa 的獨立小程式在本機不能編譯，而且只跑一次。改成整合測試，每次 CI 都會驗證。

## 做法

新增 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d150_killed_runner.rs`（在 `main.rs` 依字母序登記，限 Linux）：

1. 一個 `#[ignore]` 的輔助測試：用 `common/pty.rs` 開**兩組** PTY、各啟動一個互動模式的 `ommd`（隔離 HOME、本機假伺服器），等兩邊都出現提示列，把兩個 pid 寫進暫存檔，再依環境變數決定：一直等待、正常返回、或 panic。沒有設定該環境變數時立即返回。
2. 正式測試用 `std::env::current_exe()` 加 `--ignored --exact <輔助測試名>` 啟動它，讀到兩個 pid 之後：
   - **強制終止**：只對輔助行程送 `SIGKILL`，兩個 `ommd` 都要在期限內消失。
   - **正常返回、panic**：兩個 `ommd` 也都要消失。
   - **對照（只差一個條件）**：輔助行程在開好兩組 PTY 之後、啟動 `ommd` 之前，把兩個主控端的 `FD_CLOEXEC` 清掉，再用相同方式強制終止；兩個 `ommd` 應該**還在**。確認後由測試自己終止並回收。
3. 判斷行程是否存在要同時比對 pid 與啟動時間（`/proc/<pid>/stat` 第 22 欄），避免 pid 被重用。測試結束前（含失敗時）一定要清掉自己啟動的 pid；**只能終止自己記下的 pid，不可用名稱比對**。

若對照組的 `ommd` 也消失，代表這個測試證明不了事情：停下，把輸出寫進 Reply 回報，不要改斷言。

## 共同要求

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit；訊息以 `D-150:` 開頭，只加明確檔案。
- 本機不跑 `cargo test`、`cargo build`。測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d150_`，連跑 3 次都要通過。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 完成後把 hash 與三次的實際輸出寫進 Reply 之後（`###` 標題），通知 lead。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1148 已開，review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1148-review.md`。以下為先前紀錄。

### Lead 核對（2027-01-01）：排隊中，尚未派出

swe 名額 4/4 已滿，排在 High 項目之後。

### Lead 派工（2027-01-01）

**執行者：swe-20262775**，排在 D-419 之後。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262775`（分支 `D-150-swe-20262775`，從 main 分出）。

### Lead 審查 `23c8ff485`（2027-01-01）：通過

先用 `quick_test.py test oh-my-moda-cli d150_` 連跑 2 次並把輸出寫進 Reply；都通過後以 Bash 背景執行放行腳本（它是第 3 次）：

`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d150/run.sh > /tmp/lead-fix2/150.out 2>&1`

對照組若失敗，停下回報，不改斷言。
