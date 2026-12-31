**Task ID:** SA-220
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-followup-20261231-triage.md` 第 2 節
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的 REQ-219（以目前 main 的版本為準）

# `ommd session` 子命令與頂層命令一致

依規格實作，一個 commit。補充：

- `session rm` 只要求與 `ommd rm` 行為相同。AC-219-05 第二句（worktree 有未提交變更時拒絕）已由 pm 移到 SA-301，本單不做這項檢查。
- `session list` 要保留 `load_settings`，過期資料的清理靠它觸發。
- 同名舊單 `SA-220-swe-20261357.md`、`SA-220-swe-ommd.md` 已過期，不要參考。
- `tests/acceptance/SA-220.sh` 由 qa 改寫，本單不改。

## 步驟

1. 先讀規格與條文，核對行號（main 可能已前進）；與規格不符時寫進 Reply 通知 lead，不要自行改設計。
2. 用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。
4. 只加明確檔案，訊息以 `SA-220:` 開頭。`<wt>/docs/usage.md` 的新說明標「v0.12.0 起，尚未出版」，做法記在 `<wt>/docs/notes/swe/SA-220.md`。
5. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬或刪除既有斷言。
- 測試一律用隔離 HOME 與假金鑰。

## Reply
