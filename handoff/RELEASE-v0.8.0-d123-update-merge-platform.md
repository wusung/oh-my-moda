**Task ID:** RELEASE-v0.8.0-d123-update
**PR:** #628 https://github.com/wusung/oh-my-moda/pull/628
**分支：** RELEASE-v0.8.0-d123-update
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d123-update
**Head：** a53c7feb5112c856c937aabb0bbdb5211a45257e
**標題：** D-123: 修正 ommd update 執行權限、版本比較與預設網址
**開立：** task_pr.py 2026-12-22 23:28:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-123（v0.8.0 本線修正送 main；REQ-072 第一階段）
**分支：** RELEASE-v0.8.0-d123-update
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d123-update
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-main-prs-rel-swe-20262225.md

`ommd update` 的缺陷：更新後的新檔沒有執行權限、rc 版認不出同版號的正式版、預設更新主機不存在且寫死在程式內、下載整個檔案只有 10 秒。同一修正已隨 v0.8.0-rc.17 出版。

## 改動
- 移除不存在的預設發佈端：未設 `OMMD_UPDATE_ENDPOINT` 時不連網、不改檔，結束碼 1。
- 新檔沿用原檔權限並確保可執行。
- 版本依 SemVer 2.0.0 比較，無法解析時報錯、不更新（`update/version.rs`）。
- 查詢總逾時 10 秒；下載連線逾時 10 秒、連續 30 秒無資料即中止，不設總時間上限。
- unix 先複製備份為 `.prev`，再以一次 rename 覆蓋；失敗時刪除暫存檔（`update/replace.rs`）。
- 測試：`update/` 下的單元測試與 `tests/d123_update.rs`。
- `docs/usage.md` 不在本 PR：main 已有對應說明。

## Commit
- c633ca801：cherry-pick 自 7a305c6ce。`commands/update.rs` 有衝突：採用本修正，並保留 main 的 `oh_my_moda_model::tls::client_builder()`（SA-261）。與 7a305c6ce 只差這 2 行；該 builder 不設逾時，上述逾時不受影響。
- 7fd38904c：測試同時接受新舊 `--version` 格式（`0.1.0 (oh my jet)`、`oh-my-moda-cli 0.1.0`），與 v0.8.0 分支的測試檔逐位元組相同。
- 873159652、2fc8370ae、a53c7feb5：併入 main 與 `docs/usage.md` 的處理，最終該檔與 main 相同。

## 驗證（本機，已清除 ANTHROPIC_*、OMMD_*、CLAUDE*、MODA_*）
- `cargo check --workspace --tests`（a53c7feb5）：通過。
- `d123_update`（a53c7feb5）：9 passed、0 failed。
- 完整 `cargo test --workspace --no-fail-fast`（873159652，程式碼與 a53c7feb5 相同）：2113 passed、1 failed、1 ignored。失敗的是 D-112 加入的 `second_sigint_ends_process_and_kills_interrupt_hook`，本 PR 沒有改到相關程式；單獨重跑該測試檔 7 passed、0 failed。
- `module_lint.py --base main`：MODULE-LINT OK 542。
- Windows 替換分支沿用原邏輯，本機沒有編譯或測試，以 CI 為準。

## 驗收條件
AC-072-01～11：更新後新檔可執行、`.prev` 可執行；rc 可更新到正式版；校驗不符、下載中斷、逾時都保留舊檔且不留暫存檔；套件管理器安裝不改檔、不連網。

## 合併注意
挑回 v0.9.0-rc.6、v0.10.0-rc.1 經 `git merge-tree` 檢查無衝突；v0.8.0 會在 `update.rs` 的 2 行 TLS 衝突，由 rel-triage 合入後處理。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #628 b52b36ea99774400e1d29a926504bb418d5dd4d8（pr_merge.py）
