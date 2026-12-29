**Task ID:** D-238
**PR:** #997 https://github.com/wusung/oh-my-moda/pull/997
**分支：** D-238-swe-20262645
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-238-swe-20262645
**Head：** 897c471fb49f7950aac2266c3ca8c713a4b3e03a
**標題：** 價格表搬到共用的設定套件（純搬移）
**開立：** task_pr.py 2026-12-30 02:00:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 純搬移，`oh-my-moda-cli/src/pricing.rs` 移到 `oh-my-moda-config/src/price_table.rs`。

## 摘要（D-238 第 1 步，REQ-034）

- 供 `/usage`、狀態列與 `-p` 共用同一份價格表。單價、名稱比對與計算都沒有改。
- 只有三處必要的文字調整：引用路徑、檔頭說明的位置、移除沒有用到的 `use std::fmt::Write`。

## 不在本 PR

更正單價（第 2 步）。D-238 在第 2 步合入前維持未完成。

## 測試（GitHub Actions，commit `897c471fb`）

- cli：`d243_`、`sa096_`、`sa100_`、`sa012_`、`--lib statusline` 全部通過
- config：`--lib model_pricing` 通過
- `commands/usage/tests.rs` 屬 bin 單元測試，由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #997 67f4dba0592de54fb3b650f914310aab0017aa8d（pr_merge.py）
