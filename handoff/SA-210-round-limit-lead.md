**Task ID:** SA-210
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #489 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 489 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head 691ca7a937898e1152b8321a1e30f3e20263b7f8）
**來源：** 推進器：分支 `SA-210-swe-20261952` 的 PR #489 第 4 次退回：與 main 衝突
**先前退回的 head：** 7543fc5ed69a、c829171fd1dd、f511807a4750（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head 8573ed0929e3bf2c4dcff44b4fc88d714dc7ef0d）
**來源：** 推進器：分支 `SA-210-swe-20261952` 的 PR #489 第 5 次退回：與 main 衝突
**先前退回的 head：** 691ca7a93789、7543fc5ed69a、c829171fd1dd、f511807a4750（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head a7fcc48a28e018d3ff85a5e8f21f9ee6999a1d62）
**來源：** 推進器：分支 `SA-210-swe-20261952` 的 PR #489 第 6 次退回：CI FAIL（run 50608631344）
**先前退回的 head：** 691ca7a93789、7543fc5ed69a、8573ed0929e3、c829171fd1dd、f511807a4750（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head 3cfef490fb03d7fdf661458891f4b233f1380697）
**來源：** 推進器：分支 `SA-210-swe-20261952` 的 PR #489 第 7 次退回：與 main 衝突
**先前退回的 head：** 691ca7a93789、7543fc5ed69a、8573ed0929e3、a7fcc48a28e0、c829171fd1dd、f511807a4750（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** 3cfef490fb03d7fdf661458891f4b233f1380697 續做|作廢|排除 <理由>`；只對 head 3cfef490fb03 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

## 退回第 7 次（head 09785ee5cb85c0352c52f431a9d141d05ff06e91）
**來源：** 推進器：分支 `SA-210-swe-20261952` 的 PR #489 第 7 次退回：與 main 衝突
**先前退回的 head：** 691ca7a93789、7543fc5ed69a、8573ed0929e3、a7fcc48a28e0、c829171fd1dd、f511807a4750（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** 09785ee5cb85c0352c52f431a9d141d05ff06e91 續做|作廢|排除 <理由>`；只對 head 09785ee5cb85 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** 09785ee5cb85c0352c52f431a9d141d05ff06e91 排除 到下一版；分支反覆與 main 衝突且 CI 失敗（run 50608631344），SA-210 需求（Redo 補 ✻ Thinking… 進度列與 Completed in 摘要，還原底部列字串）仍有效，由 PM 以 release-plan.sh 排除；PR #489 關閉，merge-platform 歸檔。

## 處理結果（2026-12-21 lead）
- PR #489：已以 `python3 -I scripts/py/pr_close.py 489 --superseded-by 545 --reason "輪數上限 6 次，lead 裁決排除到下一版；且已被 PR #545 取代"` 關閉（PR-CLOSE OK #489，已被 PR #545 取代）
- Backlog SA-210：Status 改為 Pending（排除到下一版）
- merge-platform：已移至 `handoff/archive/SA-210-merge-platform.md`
- exclude-pm：`handoff/SA-210-exclude-pm.md` 已建立，等待 PM 以 release-plan.sh 排除

## 退回第 4 次（head 9be65f2eb8b654388730eab50f1250712790ecba）
**來源：** 推進器：分支 `SA-210-swe-20262165` 的 PR #590 第 4 次退回：review agent FAIL
**先前退回的 head：** 541bb3e6c79a、67af953e289a、7e592d8a5407（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head 2818ccb6415b2b08f3a90e2eb4b26a5633f7f3db）
**來源：** 推進器：分支 `SA-210-swe-20262165` 的 PR #590 第 5 次退回：CI FAIL（run 51003164059）
**先前退回的 head：** 541bb3e6c79a、67af953e289a、7e592d8a5407、9be65f2eb8b6（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。
