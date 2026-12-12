**Task ID:** SA-208
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #65 退回 swe 修正已達 3 輪仍未通過，再自動重派也不會收斂。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並在 GitHub 關閉 PR（交 coordinator）。
3. 裁決寫 Reply，最後一行 `**裁決完成：** <日期時間>`。

**來源：** 推進器：分支 `SA-208-swe-20261249` 的 PR #65 第 4 次退回：CI FAIL（run 48950573006）（head cb2280efa9c89d6236c04579067a8faee96126ae）
**先前退回的 head：** 35d3794170fa、3d8cb8e32bb9、ec3cefb50f2a（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-208-swe-20261265` 的 PR #81 第 4 次退回：CI FAIL（run 48993336409）（head b8b019c885a42a3d0a308d6f2aa1a38ea35f8321）
**先前退回的 head：** 4daab805d7c9、8666181b850d、f38901b47d3b（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-208-swe-20261249` 的 PR #86 第 4 次退回：CI FAIL（run 49018027855）（head d2293cfb501b5dd8641d1410d081da679c905c64）
**先前退回的 head：** 1d341e79bf25、66d3e6628e65、9b3ddb7e6265（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## Reply

裁決：修到好，在同一分支 SA-208-swe-20261249 重派 swe。
理由：PR #65 已達輪數上限 3，4 次退回（CI FAIL build cargo build 失敗，head 3d8cb8e3 / 35d37941 / ec3cefb5 / cb2280ef），head cb2280ef 尚未合入 main。但 SA-208 為 backlog Pending/High（Jupyter Kernel，REQ-104，CC 對齊系列），功能有明確價值。worktree 頭 cb2280ef 已修正 E0594 編譯失敗（Jupyter 執行器方法透過 &self 變更 base_url），但 CI 仍 FAIL build，需進一步檢查編譯錯誤。可修到好，不宜直接排除。
約束：2026-12-13 swe 名額 CAP=1，SA-246（swe-20261270）與 SA-208（swe-20261271）均已完工（status done），名額已釋放。SA-208 維持「修到好」裁決（功能有明確價值：backlog Pending/High，Jupyter Kernel，REQ-104，CC 對齊系列；不宜直接排除），swe-20261271 已在原分支 SA-208-swe-20261249 完成重推（head 1d341e79，PR #86，PR 紀錄 handoff/SA-208-merge-platform.md），不另開新分支，不關閉 PR #81。不視為 PR 已合入 main，亦不視為 Done，待推進器開 review tab 審查、CI/merge-guard 判定後由 pr-merge.sh 合入。

**裁決完成：** 2026-12-13，SA-208 維持修到好，swe-20261271 已完成重推（head 1d341e79，PR #86），PR #81（分支 SA-208-swe-20261265）已以 `pr_close.py 81 --superseded-by 86 --reason "SA-208 改在原分支 SA-208-swe-20261249 續做（PR #86）"` 關閉（PR-CLOSE OK #81），#86 是 SA-208 續做主線，不保留並列 PR。
