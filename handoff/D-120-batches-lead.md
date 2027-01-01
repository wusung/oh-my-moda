**Task ID:** D-120
**From:** lead　**To:** swe-ommd（批 2、3、4、5、9、11）；Claude 的 swe（批 6、7、8、10、12）
**狀態：** 批 2、3、4、5 可派，彼此不等待；批 1 就是 D-397，另有派工單

# D-120 背景工作階段常駐與接回：分批派工

## 正本

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-120/design.md`。先讀第 3、4 節；第 5 節列出 #1131 的問題與避免方式。條文：REQ-036 FR-036-11～20。

## 裁決（2027-01-01）

1. 採用 PTY 監督行程與 12 張 PR 的分法，以及第 4.1 節的共同規定。
2. 同意新增相依 `alacritty_terminal`。第 3 批的 PR 要附：授權、新增的間接相依清單、執行檔大小變化（取 GitHub 建置的結果），版本鎖定在 `Cargo.lock`。
3. #1131 不沿用，維持暫緩合併；接替的 PR 開出後由 lead 關閉。不要從 #1131 的分支複製程式。
4. 執行者照設計的分配。
5. 一批一個 worktree、一張 PR，分支名稱為 `D-120-b<批號>-swe-<編號>`。

## 每批的步驟

1. 只做設計第 4 節該列的內容；新檔放 `cli/src/commands/background/`。還沒有呼叫端的新模組，不可用 `allow(dead_code)` 掩蓋整個模組，只在該批需要的項目標註並寫明由哪一批使用。
2. 先寫該列的驗收測試，並附上拿掉關鍵行後的失敗輸出。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-120:` 開頭，只加明確檔案。
4. 測試用 `quick_test.py`，項數要大於 0；binary crate 內的單元測試只有 PR CI 會跑，能放整合測試的就放 `tests/it/d120_*.rs`。
5. 做法記在 `<wt>/docs/notes/swe/D-120.md`。hash 與實際輸出寫進本單 Reply 之後（`###` 標題，標明批號），通知 lead，停下等審查。

## 限制

- 本機不跑 `cargo test`、`cargo build`；一律隔離 HOME 與本機 stub。測試啟動的背景行程，成功或失敗都要停止並確認不在。
- Unix 專用的程式加 `cfg(unix)`，Windows 要能編譯。
- 不改前景互動模式與 `-p` 的既有測試；需要改就停下回報。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply

### Lead（2027-01-01）：批 2 指派給 swe-ommd

**執行者：swe-ommd**。D-230 送審後接著做批 2（PTY，`pty.rs`），worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-120-b2-swe-20262801`。批 2 完成後再做批 4、5、3。

### Lead 更正（2027-01-01）：批 3 的版本鎖定

`Cargo.lock` 沒有進版控。改在 `Cargo.toml` 寫 `alacritty_terminal = "=0.25.1"`。

## Reply

### lead 稽核（2027-01-01）

未結。分批派工進行中：PR #1131 有 `build-test`、`lint`、`windows-build` 三項失敗；批 2 worktree `D-120-b2-swe-20262801` 尚無 commit。
