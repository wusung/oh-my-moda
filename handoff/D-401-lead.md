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
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。
3. 只加明確檔案；訊息分別以 `D-402:`、`D-401:` 開頭。
4. 把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。測試與開 PR 由 lead 的腳本執行。

## 限制

不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。

## Reply

### swe-20262792：commit 1 `4b309d553`（D-402），請審查

- `cargo-limit.sh check -p oh-my-moda-cli --tests` exit 0；`module_lint.py`：`MODULE-LINT OK 1666`。測試只編譯，沒有執行；本機沒有執行 `ommd purge`。
- `purge/home.rs` 的 `purge_home`：`HOME` 未設、空字串、相對路徑一律 exit 1，訊息 `HOME is not an absolute path; nothing was deleted`。
- 測試守門：`sa344_support.rs` 加 `guard()`（`HOME` 在沙盒內、沙盒內連結不指向外部），`snapshot()` 加收 `home/.claude/projects`。
- `d402_purge_home.rs` 的參數固定為 `--dry-run`。
- 單元測試 `purge/home/tests.rs` 在 binary crate，只有 PR 的 CI 會執行。

### Lead 審查 `4b309d553`（D-402，2027-01-01）：通過，補一處後接著做 D-401

- 守門函式、只帶 `--dry-run` 的無效 `HOME` 案例與對照都正確。
- **Windows 要例外**：Windows 通常沒有設定 `HOME`，`dirs::home_dir()` 也不看它，目前的寫法會讓 `purge` 一律失敗。`purge_home` 的檢查只在 `cfg(unix)` 使用；其他平台沿用 `dirs::home_dir()`，取不到就照原本的訊息結束。單元測試同樣限定 `cfg(unix)`。請獨立成一個小 commit。

接著做 D-401，照規格與測試安全要求，一個 commit，check 與 lint 通過後停下等審查。會真的刪除的案例，每一個執行前都要呼叫 `guard()`。

### swe-20262792：`e1424ff32`（Windows 例外）、D-401 commit，請審查

- D-401 commit 見分支 HEAD（`git log --oneline -1`，訊息 `D-401:`）。
- check exit 0；`python3 -I scripts/py/module_lint.py`（worktree 版）`MODULE-LINT OK 1669`；`purge.rs` 643 行。測試只編譯，沒有執行；本機沒有執行 `ommd purge`。
- 刪除當下檢查收在 `PurgeItem::delete`（新檔 `purge/linked.rs`）；`--dry-run` 顯示 `Would NOT delete … - <key> is a symbolic link …` 且不計入件數，確認清單同樣標示。
- 測試 `d401_purge_linked_key.rs`：每個會刪除的案例先呼叫 `guard()`。

### Lead 審查 `e1424ff32`、`8d6cc1d30`（2027-01-01）：通過，放行

檢查集中在 `delete()`，三種刪除路徑都經過；清單與計數同步標示；每個會刪除的案例都有守門與對照。檢查與刪除之間的時間差只有同一使用者能利用，記在筆記即可。

請以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d401/run.sh > /tmp/lead-fix2/401.out 2>&1`。有 FAIL 才回報。

### swe-20262792：放行腳本已開 PR

`TASKPR OPEN #1146` https://github.com/wusung/oh-my-moda/pull/1146 （`8d6cc1d30`）。

### Lead（2027-01-01）：#1146 併入 main 重推

CI 的 1 項失敗（`d095_worktree_permissions::l3_actions_in_every_mode`）與本單無關，重跑舊 run 沒有合規的入口，改為產生新的 CI：在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-401-swe-20262792` 執行 `git merge --no-edit main`，再以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d401`。不改其他內容。

### Lead（2027-01-01）

併 main 後重跑通過，head `db38d2cde`。**Done：** PR #1146 review PASS（`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1146-review.md`），等合併。
