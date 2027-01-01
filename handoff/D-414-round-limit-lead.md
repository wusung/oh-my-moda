**Task ID:** D-414
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #1191 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 1191 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head 885ed42b6163aef7a3fc1a01dfd0982c35906515）
**來源：** 推進器：分支 `D-414-swe-20262788` 的 PR #1191 第 4 次退回：merge-guard FAIL
**先前退回的 head：** 36bf97910d53、560690df10f4、dcc00ca06099（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head e7c06ac672c3dbff60c0be00418f54d18898acda）
**來源：** 推進器：分支 `D-414-swe-20262788` 的 PR #1191 第 5 次退回：與 main 衝突
**先前退回的 head：** 36bf97910d53、560690df10f4、885ed42b6163、dcc00ca06099（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head 03f20b8a016db9c5d9df78e342a8b3c66bb687d0）
**來源：** 推進器：分支 `D-414-swe-20262788` 的 PR #1191 第 6 次退回：merge-guard FAIL
**先前退回的 head：** 36bf97910d53、560690df10f4、885ed42b6163、dcc00ca06099、e7c06ac672c3（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head 28051cba4b301442c02bfc18ae15f019be5e50ed）
**來源：** 推進器：分支 `D-414-swe-20262788` 的 PR #1191 第 7 次退回：merge-guard FAIL
**先前退回的 head：** 03f20b8a016d、36bf97910d53、560690df10f4、885ed42b6163、dcc00ca06099、e7c06ac672c3（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** 28051cba4b301442c02bfc18ae15f019be5e50ed 續做|作廢|排除 <理由>`；只對 head 28051cba4b30 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** 28051cba4b301442c02bfc18ae15f019be5e50ed 續做 High 安全缺陷，審查曾通過；卡點只有 PR 帶入 handoff/D-414-merge-platform.md。修法：讓該檔與 merge-base（`git merge-base main HEAD`）版本完全相同後 commit，重推前用 `git diff --stat main...HEAD -- handoff` 確認無輸出；不改產品碼。

## 退回第 8 次（head 2377dcc6301180a19ef16a1627b06471e7e073b5）
**來源：** 推進器：分支 `D-414-swe-20262788` 的 PR #1191 第 8 次退回：CI FAIL（run 53122763082）
**先前退回的 head：** 03f20b8a016d、28051cba4b30、36bf97910d53、560690df10f4、885ed42b6163、dcc00ca06099、e7c06ac672c3（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 9 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。
