**Task ID:** SA-246
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #66 退回 swe 修正已達 3 輪仍未通過，再自動重派也不會收斂。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-246-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並在 GitHub 關閉 PR（交 coordinator）。
3. 裁決寫 Reply，最後一行 `**裁決完成：** <日期時間>`。

**來源：** 推進器：分支 `SA-246-swe-20261244` 的 PR #66 第 4 次退回：CI FAIL（run 48953368813）（head 28644e837b4ebf7412c06b08343d4ddf4183f243）
**先前退回的 head：** 3047bd37da58、a04a52ed42ac、ed42c70be7c7（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-246-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## Reply
