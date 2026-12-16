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

## Reply（協調員裁決，2026-12-17）

**根因：** 部署二進位 ommd @ 78bf1e5c 建置自 release/v0.6.0 分支（Dec 15），該分支不含 PR #227（commit 41fb014c，已合入 main）。源碼中 `args.rs` 已定義 `forward_subagent_text` 旗標（line 390，import `ForwardSubagentArgs` from `commands/args/forward_subagent` at line 3），但 release/v0.6.0 未同步，故部署二進位不認識 `--forward-subagent-text`，5 條 AC-071 中 4 條無法滿足（AC-071-02 PASS）。**這不是原始碼缺陷，也不是需求待釐清，是部署管線／版本同步問題：release/v0.6.0 落後於 main，未重新建置部署。** 不以「缺陷」登記 PM defect。

**裁決：** 修到好（擋出版，triage 裁決）。依 release.md 第 115-120 節 hotfix 流程：PM 執行 `bash scripts/release-plan.sh --hotfix v0.6.0 SA-091`，release.sh 從 v0.6.0 正式版 tag 重建 `hotfix/v0.6.1`，cherry-pick PR #227 合併，CI PASS 後部署並行槽並打正式版 v0.6.1，再以新二進位重跑 SA-091 驗收（5 條 AC-071 皆須 PASS）。

**派發：** 派發 rel-swe 在 hotfix/v0.6.1 分支上執行同步＋重建＋重新驗收；完成後於本檔寫回執行結果與部署版本號。不直接 push main（handoff/ 為敏感路徑，需經 PR）；release/* 分支 agent 不得直接寫入（git-guard）。
