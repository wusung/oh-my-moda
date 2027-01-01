# D-391：`Bash` 前景 `timeout` 與 `description`

**From:** lead　**To:** （派工時填）　**Date:** 2027-01-01　**優先級：** Medium
**執行者：** （派工時填）
**前置：** SA-415 合入 main。與 SA-432、SA-430 依序進行，不可同時。
**Worktree：** （派工時建立，以下簡稱 `<wt>`）

## 目標

`Bash` 前景呼叫目前忽略模型給的 `timeout`，只認 `OMMD_BASH_TIMEOUT_SECS`（預設 30 秒）；`description` 也不顯示。改為照 Claude Code。

- **規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-391」一節，以它為準。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md` 的 FR-250-04-01、04-03。

## 裁決

1. `OMMD_BASH_TIMEOUT_SECS` 保留，且優先於 `BASH_DEFAULT_TIMEOUT_MS`；單位維持秒。
2. `description` 由模型控制，只能附在命令旁邊，不得取代或擠掉命令。畫面寬度不足時先截斷 `description`。
3. 背景命令的時限不在本單改。

## 步驟

1. 四個 commit 依規格順序：解析（未接線）→ 接線與訊息 → 顯示 → 端到端測試與文件。每個 commit 完成後通知 lead 審查，等待期間可接著做。
2. 每個 commit 前，在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-391:` 開頭。
3. 測試一律用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>` 在 GitHub Actions 執行，項數要大於 0。本機不跑 `cargo test`、`cargo build`。時間相關的斷言比較「有沒有執行到後半段」，不要比較秒數。
4. 既有測試若依賴 30 秒預設或舊訊息，先列在 Reply，再改成設定 `OMMD_BASH_TIMEOUT_SECS`；不可直接刪斷言。
5. 使用說明標「v0.12.0 起，尚未出版」，寫明不相容事項與維持舊行為的設定方式。做法記在 `<wt>/docs/notes/swe/D-391.md`。
6. commit 與實際輸出寫進 Reply 之後（`###` 標題）。

不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。

## Reply

**Done：**（lead 2027-01-01）PR #1196 已合入 main（`4b701dd58fee`）；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1196-review.md`。

### lead 稽核（2027-01-01）

未派。等 SA-415（PR #1142）合入。

### Lead（2027-01-01）：swe-ommd 已接手，前置未滿足，先不改程式

自動派工在前置合入前把本單給了 swe-ommd（`D-391-swe-20262825.md`）。歸屬不變，不派給 swe-N。

- swe-ommd：#1142（SA-415）合入 main 前不改程式。合入後在 worktree 併 main，再依本單實作。
- #1142 目前 CI 全過、與 main 無衝突，等 review 與合併。
