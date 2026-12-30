**Task ID:** D-042
**PR:** #1050 https://github.com/wusung/oh-my-moda/pull/1050
**分支：** D-042-swe-20262711
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-042-swe-20262711
**Head：** 638117a5838082c5e7bada137868fac783ac5fc2
**標題：** /context 網格框線對齊，長文字換行
**開立：** task_pr.py 2026-12-31 00:45:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-042：修正 `/context` 網格模式框線沒有對齊（REQ-080）。

行為變更：
- 網格每行固定 62 欄，以顯示寬度計算，中文與長文字不再讓右框線偏移。
- 長建議與 `/context all` 的長路徑改為換行，不截斷；token 數接在名稱的最後一行。

測試（GitHub Actions，commit `01fee90a7`）：
- oh-my-moda-agent `--lib context_command` 23 項通過（run 52789187080）
- 以下為 oh-my-moda-cli：
  - `sa349_` 7 項通過（run 52790221051）
  - `sa347_` 66 項通過（run 52790987415）
  - `d124_` 16 項通過（run 52791865840）
  - `d186_` 開 PR 前沒有單獨執行，由 PR 的完整 CI 執行

`docs/usage.md` 已更新。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1050 549cc60f9bebc8d445fca497ff09f63a783508b1（pr_merge.py）
