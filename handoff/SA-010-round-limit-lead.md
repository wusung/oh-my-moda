**Task ID:** SA-010
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #37 退回 swe 修正已達 3 輪仍未通過，再自動重派也不會收斂。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並在 GitHub 關閉 PR（交 coordinator）。
3. 裁決寫 Reply，最後一行 `**裁決完成：** <日期時間>`。

**來源：** 推進器：分支 `SA-010-swe-20261226` 的 PR #37 第 4 次退回：與 main 衝突（head 500db34e63b3767c09866e3bc65f49f269a6c856）
**先前退回的 head：** 19e4d73eb4b9、4af7632450ab、94cc85ae7fbb（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-010-swe-20261226` 的 PR #37 第 5 次退回：與 main 衝突（head 919ca7cfe0f9def32d85e2084f814af605533ae6）
**先前退回的 head：** 19e4d73eb4b9、4af7632450ab、500db34e63b3、94cc85ae7fbb（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-010-swe-20261226` 的 PR #37 第 5 次退回：與 main 衝突（head 9470fba749e5054b975f9d65716adfcb06a4a941）
**先前退回的 head：** 19e4d73eb4b9、4af7632450ab、500db34e63b3、94cc85ae7fbb（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## Reply
coord: 依照 SA-010-verify-fail，決議在同一分支 SA-010-swe-20261226 上修復實作缺陷（name-based resume、退出碼、plugin 編譯等），請 swe 按建議修正點修改、cargo check、commit，然後重新開 PR。2026-12-10

**裁決完成：</p>2026-12-12，swe 上限 3/3 滿，派出的交接單絕對路徑待 swe 名額釋出後開立。**