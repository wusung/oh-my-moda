**Task ID:** SA-303
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #490 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 490 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

**Done：** SA-303 輪數上限裁決已完成（2026-12-21 lead）。PR #490 已關閉（PR-CLOSE OK #490）；backlog SA-303 改為 Pending（排除到下一版）；`handoff/SA-303-merge-platform.md` 已移至 `handoff/archive/`；`handoff/SA-303-exclude-pm.md` 已建立，等待 PM 以 release-plan.sh 排除。詳見檔尾 `## 處理結果（2026-12-21 lead）` 段。
## 退回第 4 次（head b942d3c5a11427e4a6836108ad615e8c9298556a）
**來源：** 推進器：分支 `SA-303-swe-20261953` 的 PR #490 第 4 次退回：與 main 衝突
**先前退回的 head：** 648e89f6984f、c391cb30d198、ecca006d1fe9（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head c1330abecdc58de0334ed25b13d0f1d057bc1527）
**來源：** 推進器：分支 `SA-303-swe-20261953` 的 PR #490 第 5 次退回：CI FAIL（run 50604721473）
**先前退回的 head：** 648e89f6984f、b942d3c5a114、c391cb30d198、ecca006d1fe9（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head 7ed34c9480748fe94777906b1fcdeb770f50cc18）
**來源：** 推進器：分支 `SA-303-swe-20261953` 的 PR #490 第 6 次退回：CI FAIL（run 50609654082）
**先前退回的 head：** 648e89f6984f、b942d3c5a114、c1330abecdc5、c391cb30d198、ecca006d1fe9（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head bdf9a6ec0b32beaa54328d938e755a6eb6486352）
**來源：** 推進器：分支 `SA-303-swe-20261953` 的 PR #490 第 7 次退回：CI FAIL（run 50613116668）
**先前退回的 head：** 648e89f6984f、7ed34c948074、b942d3c5a114、c1330abecdc5、c391cb30d198、ecca006d1fe9（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** bdf9a6ec0b32beaa54328d938e755a6eb6486352 續做|作廢|排除 <理由>`；只對 head bdf9a6ec0b32 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

## 退回第 7 次（head 7a6e5c5d1e353f057a113fcf626a0d76cac2f1b5）
**來源：** 推進器：分支 `SA-303-swe-20261953` 的 PR #490 第 7 次退回：review agent FAIL
**先前退回的 head：** 648e89f6984f、7ed34c948074、b942d3c5a114、c1330abecdc5、c391cb30d198、ecca006d1fe9（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** 7a6e5c5d1e353f057a113fcf626a0d76cac2f1b5 續做|作廢|排除 <理由>`；只對 head 7a6e5c5d1e35 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** 7a6e5c5d1e353f057a113fcf626a0d76cac2f1b5 排除 到下一版；分支反覆與 main 衝突、CI 失敗（scripts-e2e，run 50613116668）且 review agent 多次 FAIL，SA-303 需求（互動輸入改為 raw-mode 行編輯器 REQ-285）仍有效，由 PM 以 release-plan.sh 排除；PR #490 關閉，merge-platform 歸檔。

## 處理結果（2026-12-21 lead）
- PR #490：已以 `python3 -I scripts/py/pr_close.py 490 --reason "輪數上限 6 次，lead 裁決排除到下一版；分支反覆與 main 衝突、CI 失敗、review agent 多次 FAIL"` 關閉（PR-CLOSE OK #490）
- Backlog SA-303：Status 改為 Pending（排除到下一版）
- merge-platform：已移至 `handoff/archive/SA-303-merge-platform.md`
- exclude-pm：`handoff/SA-303-exclude-pm.md` 已建立，等待 PM 以 release-plan.sh 排除
