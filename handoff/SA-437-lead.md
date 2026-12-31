# SA-437：`blockReadsOutsideWorkingDirectories` 開啟時，Bash 讀外部檔案要詢問

**From:** lead　**To:** （派工時填）　**Date:** 2027-01-01　**優先級：** Medium
**執行者：** （派工時填）
**Worktree：** （派工時建立，以下簡稱 `<wt>`）

## 目標

使用者開啟 `permissions.blockReadsOutsideWorkingDirectories` 後，`read` 讀不到外部檔案，但 `bash cat` 讀得到（部署版 1ff1828ae 實測）。改為任何權限模式都要詢問，`-p` 拒絕，allow 規則不能放行。

- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-172-block-outside-working-directories.md` 末節與 AC-437-01。
- **規格（逐檔做法、命令清單、必過測試）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md`。以它為準，本單只列裁決與步驟。

## 裁決

1. 只看設定鍵，不套用到受限模式；沙箱啟用時仍詢問。
2. `if`、`for`、`{ }`、`$(…)` 不因結構本身詢問，但其中的讀檔命令照樣檢查。sa 正在補測 Claude Code；結果若不同，lead 會寫在本單末尾，開工前先看。
3. 直譯器與不認得的程式照常放行，使用說明要寫明這個限制，並指引使用 `sandbox.filesystem.denyRead`。
4. 不改 `bash_files` 現有的命令表，否則 `Read()` 規則的行為會跟著變。
5. 不提供「不再詢問」選項。

## 步驟

1. 三個 commit 依規格順序：分析器（未接線）→ 接線 → 端到端測試、使用說明與筆記。每個 commit 完成後通知 lead 審查，等待期間可接著做。
2. 每個 commit 前，在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-437:` 開頭。
3. 測試一律用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>` 在 GitHub Actions 執行，項數要大於 0。本機不跑 `cargo test`、`cargo build`。
4. 測試用隔離的 HOME 與暫存目錄，外部檔案也放在暫存目錄內，不讀取真實家目錄。每個「拒絕」都要斷言外部檔案的內容沒有出現在任何送往模型的請求。
5. 使用說明標「v0.12.0 起，尚未出版」，並寫明 `-p` 原本可執行的命令會改為拒絕。
6. commit 與實際輸出寫進 Reply 之後（`###` 標題）。

不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262796**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796`，分支 `SA-437-swe-20262796`，從目前的 main 開出。
- sa 仍在補測 `if`、`for`、大括號群組、`$(…)`。先照裁決第 2 點做第 1 個 commit，把這幾項集中在一處判斷，結果不同時才容易改。
- 正在跑的放行腳本有 FAIL 時，先處理那一項。
