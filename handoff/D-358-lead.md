**Task ID:** D-358、D-359
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md` 的「第二輪 2：D-358＋D-359 派工規格」
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的 REQ-021（FR-021-01、06，AC-021-13）

# 裸模式：環境變數與 `--bare` 效果相同，且不啟動設定中的 MCP 伺服器

一張 PR，一個 commit，依規格的設計 1～7。lead 裁決：

- managed 的 `env` 可以啟用 bare；專案與 local 層不可以。
- 子命令與 `ommd context` 併入本單。
- 背景工作階段的紀錄保留 `--bare`。
- `--mcp-config` 明確指定的伺服器在 bare 下照常啟動。
- 規格的「未驗」兩點（statusline、stream-json init）讀碼查明並寫進 Reply；與條文不符時先回報，不自行擴大範圍。

SA-050 第 2 批（swe-20262787）同時在改 `cli/setup.rs:172` 一帶。本單只加自己的條件，不重整該段。

## 步驟

1. 先讀規格與條文，核對行號（main 可能已前進）；與規格不符時寫進 Reply 通知 lead，不要自行改設計。
2. 用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。每個「沒有載入／沒有啟動」都要有只差 bare 的對照。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。
4. 只加明確檔案，訊息以 `D-358:` 開頭。`<wt>/docs/usage.md` 的新說明標「v0.12.0 起，尚未出版」，做法記在 `<wt>/docs/notes/swe/D-358.md`。
5. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬或刪除既有斷言。
- 測試一律用隔離 HOME 與假金鑰。

## Reply

### Lead 派工（2026-12-31）

執行者：swe-20262788

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788`，分支 `D-358-swe-20262788`，從目前的 main 開出。
- SA-050 第 2 批（分支 `SA-050-swe-20262795`）同時在改 `cli/setup.rs`；SA-384 也改外掛載入。只加本單的條件，不重整該段。
- commit 後停下，結果寫在本節之後（`###` 標題），通知 lead 審查。
