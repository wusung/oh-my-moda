**Task ID:** SA-181
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #1234 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 1234 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head 4a0d6d9f64d3bdc5eb5efc7a3d32464ed7df429c）
**來源：** 推進器：分支 `SA-181-swe-20263046` 的 PR #1234 第 4 次退回：CI FAIL（run 53249401907）
**先前退回的 head：** 104183d0d020、76a9c2efc2ad、d6fd40245287（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head 93fd56ee49010186205c52082857294ef9478380）
**來源：** 推進器：分支 `SA-181-swe-20263046` 的 PR #1234 第 5 次退回：CI FAIL（run 53256355298）
**先前退回的 head：** 104183d0d020、4a0d6d9f64d3、76a9c2efc2ad、d6fd40245287（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head 8bbe5fa81080d6b67a7aaaba9288afe4ed285445）
**來源：** 推進器：分支 `SA-181-swe-20263046` 的 PR #1234 第 6 次退回：與 main 衝突
**先前退回的 head：** 104183d0d020、4a0d6d9f64d3、76a9c2efc2ad、93fd56ee4901、d6fd40245287（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。
