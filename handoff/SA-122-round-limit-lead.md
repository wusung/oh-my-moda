**Task ID:** SA-122
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #1221 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 1221 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head 5fb23189331f8fc680d7130c6acb31a3e71f2658）
**來源：** 推進器：分支 `SA-122-swe-20263013` 的 PR #1221 第 4 次退回：CI FAIL（run 53204080491）
**先前退回的 head：** 8a9e797cda40、e611664db414、fe560d78a838（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head c497026d018faa443652ec9019f12f6745453d34）
**來源：** 推進器：分支 `SA-122-swe-20263013` 的 PR #1221 第 5 次退回：CI FAIL（run 53269641618）
**先前退回的 head：** 5fb23189331f、8a9e797cda40、e611664db414、fe560d78a838（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head 0fcf2e0fcf8a37b8074e97becd26f186cc06ece2）
**來源：** 推進器：分支 `SA-122-swe-20263013` 的 PR #1221 第 6 次退回：CI FAIL（run 53275286165）
**先前退回的 head：** 5fb23189331f、8a9e797cda40、c497026d018f、e611664db414、fe560d78a838（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head aad2e850f002e421a046e59bbf3d312588c09218）
**來源：** 推進器：分支 `SA-122-swe-20263013` 的 PR #1221 第 7 次退回：merge-guard FAIL
**先前退回的 head：** 0fcf2e0fcf8a、5fb23189331f、8a9e797cda40、c497026d018f、e611664db414、fe560d78a838（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** aad2e850f002e421a046e59bbf3d312588c09218 續做|作廢|排除 <理由>`；只對 head aad2e850f002 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** aad2e850f002e421a046e59bbf3d312588c09218 續做 只剩分支帶了 handoff/ 檔與一項 d135 堆疊溢位測試，小修。
