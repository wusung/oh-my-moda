**Task ID:** SA-055
**From:** swe-1005
**To:** platform
**Subject:** Release SA-055（`-w` / `--worktree` 旗標）
**Date:** 2026-12-04

## Main hash
3863cc9（`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%H`）

## 變更摘要
- `oh-my-omda/crates/oh-my-omda-cli/src/main.rs`
  - 新增 `-w` / `--worktree [NAME]` 參數（`num_args = 0..=1`，可省略名稱自動產生 `omd-<8hex>`）。
  - 新增 `setup_worktree()`：於 `<repo-root>/.omd-worktrees/<name>` 以 `git worktree add -b <name>` 建立標準 worktree，並將程序 cwd 切換進去；git 不可用／非 repo 時輸出明確錯誤並 exit 1。
  - 新增 `validate_worktree_name()`：名稱僅允許 ASCII 英數與 `- _ .`，拒絕 `..`、首尾 `.`、`.lock` 結尾、>64 字元。
- `oh-my-omda/crates/oh-my-omda-cli/tests/worktree.rs`（新）：AC-055-01~04、NFR-055-02 共 5 個整合測試。
- 文件：`docs/test-reports/SA-055.md`、`docs/qa/SA-055.md`。

## 驗證狀態
- `cargo build --workspace` ✅；`cargo test --workspace` ✅（全綠；一次性 flaky：`oh-my-omda-agent subagent_tools_test`，重跑 6 次全過，與本變更無關）。
- 手動實測：named worktree、自動命名 worktree、`git worktree list` 可見、非 git 目錄報錯 exit 1，皆 PASS。
- QA 報告：`/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-055.md`（FR/NFR/AC 全 ✅）
- 測試報告：`/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-055.md`

## 部署指令
`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-055`

## 注意事項
- 僅影響 `omd` binary；新旗標未指定時行為完全不變。
- 未觸碰 REQ-049 / SA-047 / SA-050 / SA-053 / SA-054。
- 已 known：新 worktree 會讓主工作樹出現未追蹤目錄 `.omd-worktrees/`（預期行為）。
