**Task ID:** D-401（同一張 PR 併 D-402）
**From:** lead　**To:** swe-20262792
**執行者：swe-20262792**
**優先度：** High（會刪錯檔案）。排在 SA-396 測試改寫之後，立即開始。

`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-401-swe-20262792`，分支 `D-401-swe-20262792`，已從 main 建好。

# `ommd purge` 刪到不該刪的檔案

- **D-402**：`HOME` 是空字串、相對路徑或未設定時，退回真實家目錄或指向專案內。
- **D-401**：`~/.claude/projects/<key>` 是連結時，會穿過連結刪除目標內的檔案。

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-401、D-402」一節，全部採用（根因、改法、測試表）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的 REQ-069 FR-069-21、22，AC-069-23。

## Commit

1. 測試守門、`purge_home`、D-402。`purge_home` 放新檔，不加進 `purge.rs`。
2. D-401，連同 `--dry-run` 與確認清單的「不會刪除」標示、`<wt>/docs/usage.md`（標「v0.12.0 起，尚未出版」）、`<wt>/docs/notes/swe/D-401.md`。

## 安全要求（必須遵守）

1. **不在本機執行 `ommd purge`，包含 `--dry-run`。** 測試只在 GitHub Actions 執行。
2. **無效 `HOME` 的測試一律只帶 `--dry-run`，絕不帶 `-y` 或 `-i`。** 修正前它會指向真實家目錄。
3. 會真的刪除的測試，執行前先斷言 `HOME` 是暫存目錄內的絕對路徑，且連結的目標也在暫存目錄內。
4. 每個「沒有刪除」都要有只差一個條件的「有刪除」對照。

## 每個 commit 的步驟

1. 用 Edit／Write 修改 `<wt>` 內的檔案；新測試檔依字母序登記到 `tests/it/main.rs`。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。
3. 只加明確檔案；訊息分別以 `D-402:`、`D-401:` 開頭。
4. 把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。測試與開 PR 由 lead 的腳本執行。

## 限制

不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。

## Reply
