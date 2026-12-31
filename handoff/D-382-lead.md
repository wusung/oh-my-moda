**Task ID:** D-382
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium（安全），沒有前置，一張 PR、一個 commit

# ommd 內部執行 git 時，不執行 repo 設定的 core.fsmonitor

## 問題（triage 已實測，部署版 1ff1828ae）

已信任的 repo 若設了 `core.fsmonitor`，`ommd -p` 內部執行 `git ls-files`、`git status` 時會執行那支程式 4 次，它拿得到 `GITHUB_TOKEN`、`NPM_TOKEN`、`AWS_SECRET_ACCESS_KEY` 與自訂標頭。模型金鑰拿不到；未受信任的資料夾不會觸發。Claude Code 2.1.358 啟動階段的內部 git 全部帶 `-c core.fsmonitor=`，不會觸發。

實測內容與呼叫位置：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next5-20261231-triage.md` 的「D-382 實測結果」。

## 改法

- `<wt>/oh-my-moda/crates/oh-my-moda-agent/src/repo_git.rs` 的 `command_at` 受信任分支，一律在子命令之前加上 `-c core.fsmonitor=false`。未受信任分支與 `gh`／`glab` 的既有處理先核對是否已涵蓋，缺少才補。
- `<wt>/oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install/git_install.rs` 不經共用入口，核對後同樣處理。
- 其他直接執行 git 的位置以 `rg` 再查一次，結果寫進 Reply。
- 只處理 `core.fsmonitor`。`core.hooksPath` 與 `post-checkout` 不在本單。
- 模型用 Bash 執行的 `git` 不受影響，不可改。

## 必過測試（探針程式只記錄變數名稱，不記值；隔離 HOME、暫存 repo、假憑證）

新檔 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d382_fsmonitor.rs`，在 `main.rs` 依字母序登記。

| 斷言 | 對照 |
|---|---|
| 受信任、`-p`：探針執行 0 次 | 同一個 repo 直接執行 `git status`：探針有執行 |
| 受信任、建立 worktree 的路徑：0 次 | 同上 |
| 受信任、code review 取得差異的路徑：0 次 | 同上 |
| 未受信任：0 次 | 同上 |
| 模型用 Bash 執行 `git status`：探針有執行（行為不變） | 沒有設定 `core.fsmonitor`：0 次 |

`command_at` 另加單元測試，確認 `-c` 位於子命令之前。

## 步驟

1. 先讀上述檔案，再用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-382:` 開頭。
3. 在 GitHub Actions 依序執行（項數都要大於 0）：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d382_`，再把 `d382_` 換成 `d114_`；最後 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib`。本機不跑 `cargo test`、`cargo build`。
4. 使用說明加一句：ommd 內部的 git 不使用 `core.fsmonitor`，大型 repo 會少掉這項加速；標「v0.12.0 起，尚未出版」。做法記在 `<wt>/docs/notes/swe/D-382.md`。
5. commit 與實際輸出寫進 Reply 之後（`###` 標題），再通知 lead。

不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262775**

`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775`，分支 `D-382-swe-20262775`。順序：D-383 → SA-416 失敗原因 → 本單 → SA-420 第 2 個 commit。

### Lead 追加（2027-01-01）：併入 D-385（git hooks 的同類問題）

同一個 PR、第 2 個 commit，訊息以 `D-385:` 開頭。實測：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next5-20261231-triage.md` 的「D-385 實測結果」。

- 在同一個位置加 `-c core.hooksPath=/dev/null`；`gh`／`glab` 的既有處理同步。
- git 2.54 以上可用設定定義 hook（`hook.<名>.command`），不受 `core.hooksPath` 控制。列出該 repo 生效設定中的 hook 名稱，逐一加 `-c hook.<名>.enabled=false`；讀取設定的那次 git 呼叫本身不會執行 hook。名稱含特殊字元時要正確傳遞，不可經過 shell。讀取設定失敗時，未受信任分支怎麼做就照做，並在 Reply 說明。先實作，本機的 git 是 2.53，這一段只能驗證參數有帶上，請在 Reply 註明沒有實際驗證。
- 測試：受信任的 `-p` 與 `--worktree`，`post-checkout`、`reference-transaction`、`post-index-change` 都是 0 次，worktree 仍建立成功；`.git/hooks`、`core.hooksPath` 絕對路徑、相對路徑三種寫法都要測。對照：手動 `git worktree add` 有觸發；模型用 Bash 執行 `git commit` 仍執行 hook。
- 使用說明寫明：ommd 內部建立 worktree 時不執行 `post-checkout`，依賴它安裝相依套件的專案要自行執行。

### Lead 審查 `b240eeea8`（Commit 1，2027-01-01）：通過，請接 Commit 2（D-385）

- 共用入口、`gh`／`glab`、外掛 `git clone`、`check-ignore` 都已涵蓋，lead 以 `rg` 核對沒有遺漏。測試各有「探針本身有效」的對照，並確認路徑真的走到。
- Commit 2 請一併補：環境已有 `GIT_CONFIG_COUNT` 時，使用者原本的設定仍在、我們的覆寫接在後面。這段目前沒有測試；讀取環境的部分抽成可傳入數值的函式，單元測試就不必改環境變數。
- 之後的放行腳本由 lead 在 Commit 2 通過後提供。
