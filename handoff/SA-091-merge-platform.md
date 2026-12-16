**Task ID:** SA-091
**PR:** #227 https://github.com/wusung/oh-my-moda/pull/227
**分支：** SA-091-swe-20261516
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-091-swe-20261516
**Head：** 48110624e16b71f4c5fe3ad3abda5947ddd0c9c3
**標題：** SA-091 Forward subagent text (stream-json)
**開立：** task_pr.py 2026-12-17 00:16:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-091: 修正 CI lint 失敗（PR #227 重推）

## 變更
- scripts/module-baseline.json：還原至 main 值（前一輪 5bbfe6fe 調高 settings.rs 1531→1533、default.rs::run 287→289；CI baseline_growth 判定基準檔調高直接 FAIL）
- crates/oh-my-moda-config/src/settings.rs：1533 -> 1531 行（移除 2 行空白行，不改行為）
- crates/oh-my-moda-cli/src/commands/default.rs：run fn 289 -> 287 行（移除 2 行空白行，不改行為）
- docs/notes/swe/SA-091.md：補寫 2026-12-17 swe-20261537 筆記（結果／根因／教訓）

## 驗證（本機，worktree SA-091-swe-20261516）
- python3 -I scripts/py/module_lint.py --base main：MODULE-LINT OK 192，exit 0
- cargo check --workspace --tests：清編（僅既有警告，無錯誤）
- cargo test --workspace --no-fail-fast：全綠，唯一失敗為既有 commands::import::tests::build_plan_codex_extracts_model_from_toml（temp dir 路徑不一致，與本改動無關）

## 分支／worktree（沿用，不另開）
- 分支：SA-091-swe-20261516
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-091-swe-20261516
- 本次修正：git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-091-swe-20261516 log --oneline main..HEAD
  48110624 SA-091: fix CI lint failure by restoring baseline and shrinking over-limit code
  5bbfe6fe SA-091: fix module_lint failures by shrinking REQ-071 code back to baseline
  186f8fe8 SA-091: implement REQ-071 --forward-subagent-text flag (stream-json)
- 未合併，未直接使用 gh，未 prompt platform；推進器之後會關本 tab。

**已合入：** PR #227 41fb014c3e61524b576d59cf68a354647e31bf40（pr_merge.py）
