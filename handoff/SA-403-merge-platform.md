**Task ID:** SA-403
**PR:** #995 https://github.com/wusung/oh-my-moda/pull/995
**分支：** SA-403-swe-20262642
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-403-swe-20262642
**Head：** 1b40711cb5abf158a36f6fdb3d037e2e2ac8911d
**標題：** 組織可限制能啟動的 ommd 版本
**開立：** task_pr.py 2026-12-30 01:34:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-403 第 1 批，REQ-340 FR-340-03～05）

組織管理者可在 managed 設定限制能啟動的 ommd 版本。

- 新增 `requiredMinimumVersion`、`requiredMaximumVersion`。版本不符時不啟動，顯示上下限與目前版本，結束碼 1。
- 比較 ommd 自己的版本（SemVer），等於上下限時可以啟動；候選版低於同號的正式版。
- `ommd update`、`ommd install`、`ommd doctor` 與 `--version` 照常可用。
- `ommd update` 不更新到高於上限的版本。
- 只讀 managed 設定。其他來源的同名鍵與無效的值都忽略，不警告，與 Claude Code 相同。
- 只在啟動時檢查，執行中的會話不受影響（AC-340-06：檢查只在 `main` 呼叫一次，沒有另寫測試）。
- 使用說明更新在 `docs/usage.md`。

## 尚未包含（第 2 批）

`claudeMd`、`companyAnnouncements`。

## 測試（GitHub Actions，commit `1b40711cb`）

- cli：`sa403_` 3、`d123_` 10、`sa102_` 6、`doctor` 11、`sa317_` 12、`d174_` 24 passed
- `src/setup/version_gate/tests.rs` 屬 bin 單元測試，由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #995 bd9330ef3505442893ea28bb2f5e16382631c9c8（pr_merge.py）
