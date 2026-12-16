**Task ID:** SA-087
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #214 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，等 lead 在 Reply 寫「續做」或作廢／排除（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-087-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（Reply 寫「續做」：推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 214 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-087-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 裁決寫 Reply（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>），最後一行 `**裁決完成：** <日期時間>`。

**來源：** 推進器：分支 `SA-087-swe-20261506` 的 PR #214 第 4 次退回：CI FAIL（run 49809153700）（head a2afcd7d4f459889af9e9c1894f2de6212a48097）
**先前退回的 head：** 50f1235ff969、f42f487c7049、fdcc94c500d6（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-087-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉或寫裁決。

## Reply

裁決：續做。SA-087 PR #214 已退回 4 輪，全部為 CI FAIL（job=lint），分類「實作缺陷」，非需求不清、非分支過舊，可透過 swe 修復解決。此為第 4 輪，仍在推進器自動續做至第 6 輪範圍內；p1EM swe agent 正在同一分支 `SA-087-swe-20261506` 處理（cargo check 已通過，cargo test 執行中）。不關閉 PR、不排除、不作廢，不動 backlog（已為 Pending）、不移 merge-platform 至 archive。

git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h：5d3d7459
ls handoff/archive | grep SA-087：（無結果，archive 中無 SA-087）

**裁決完成：** 2026-12-16 22:45:00
