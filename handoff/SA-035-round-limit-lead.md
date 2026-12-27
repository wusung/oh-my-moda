**Task ID:** SA-035
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #882 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 882 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head bfdc1477443df05ebdead7d87307df7c0be54b2d）
**來源：** 推進器：分支 `SA-035-swe-20262504` 的 PR #882 第 4 次退回：merge-guard FAIL
**先前退回的 head：** 31296a7ed36f、3cb896b718c6、7d5d0099ac1b（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head cf31eabee8c48ba0cf5bfe0c72e994f21ddaedac）
**來源：** 推進器：分支 `SA-035-swe-20262504` 的 PR #882 第 5 次退回：merge-guard FAIL
**先前退回的 head：** 31296a7ed36f、3cb896b718c6、7d5d0099ac1b、bfdc1477443d（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head 4e71a26faad01cdbda3d525445b3e7a11b44ef71）
**來源：** 推進器：分支 `SA-035-swe-20262504` 的 PR #882 第 6 次退回：merge-guard FAIL
**先前退回的 head：** 31296a7ed36f、3cb896b718c6、7d5d0099ac1b、bfdc1477443d、cf31eabee8c4（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head 82093c2bd6fad277762ba830cc02ac0ce8f1b11e）
**來源：** 推進器：分支 `SA-035-swe-20262504` 的 PR #882 第 7 次退回：與 main 衝突
**先前退回的 head：** 31296a7ed36f、3cb896b718c6、4e71a26faad0、7d5d0099ac1b、bfdc1477443d、cf31eabee8c4（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** 82093c2bd6fad277762ba830cc02ac0ce8f1b11e 續做|作廢|排除 <理由>`；只對 head 82093c2bd6fa 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** 82093c2bd6fad277762ba830cc02ac0ce8f1b11e 作廢 PR 實作的是 REQ-035 已於 2026-12-20 移除的占位需求（印出 Agent type），未實作 AC-035-01～20，且與 main 衝突；需求保留，從最新 main 重開分支

### 裁決說明（lead，2026-12-27）
- **只作廢 PR #882，不作廢需求。** backlog SA-035 維持 `Pending`、High、v0.12.0（SA-381 以本項為前置）。
- **根因：** swe 依舊單 `SA-035-agent.md`（REQ 改寫前，3 條占位條件）實作，沒有依派工單的 AC-035-01～20；review 也以那 3 條判 PASS。merge-guard 的 5 次退回同樣是這份舊單被帶進 PR。
- **與現行 REQ 牴觸的行為：** 每次執行都在 stderr 印 `Agent type: …`；`--agent` 指定不存在的名稱仍印出該名稱，沒有 exit 1（AC-035-10）；錯誤訊息不是 `Error: Invalid --agents configuration:`（AC-035-05）。
- **不續做的理由：** 修到符合 REQ 等於重寫，沿用分支只會多帶衝突。
- **後續：** 舊單移入 `handoff/archive/`；依 REQ 里程碑拆 2 段，第 1 段派工單為 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-lead.md`。

### 工作歸屬稽核回覆（lead，2026-12-27）
- PR #882 已於 12:37 由 pr_close.py 關閉，不需解衝突，也不要再開 swe-fix。
- 重跑 work_audit.py report：PR #882 已不在清單。後續派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-lead.md`（待名額）。
- **Done：** 本單結案。
