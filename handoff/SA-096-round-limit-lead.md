**Task ID:** SA-096
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #275 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 275 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head 1d1394a54b9619eefb16a0602872c8e4e1539f13）
**來源：** 推進器：分支 `SA-096-swe-20261604` 的 PR #275 第 4 次退回：與 main 衝突
**先前退回的 head：** 07bbaff34b3f、b3fdb5bc4f86、ba3936d5b812（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head 41e128ec847bfa8f1a4ffb55ce8680b0e3221585）
**來源：** 推進器：分支 `SA-096-swe-20261604` 的 PR #275 第 5 次退回：CI FAIL（run 50052758014）
**先前退回的 head：** 07bbaff34b3f、1d1394a54b96、b3fdb5bc4f86、ba3936d5b812（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head df3db30c67bedfbb835eff9c729fccbb2f2d27b3）
**來源：** 推進器：分支 `SA-096-swe-20261604` 的 PR #275 第 6 次退回：CI FAIL（run 50057382211）
**先前退回的 head：** 07bbaff34b3f、1d1394a54b96、41e128ec847b、b3fdb5bc4f86、ba3936d5b812（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head 8aa5cf1df97ef9260c4886e96b6d927ebbc45d0d）
**來源：** 推進器：分支 `SA-096-swe-20261604` 的 PR #275 第 7 次退回：review agent FAIL
**先前退回的 head：** 07bbaff34b3f、1d1394a54b96、41e128ec847b、b3fdb5bc4f86、ba3936d5b812、df3db30c67be（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** 8aa5cf1df97ef9260c4886e96b6d927ebbc45d0d 續做|作廢|排除 <理由>`；只對 head 8aa5cf1df97e 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** 8aa5cf1df97ef9260c4886e96b6d927ebbc45d0d 續做（修到好），不排除、不作廢。

理由：
- SA-096 為 PR 檢查沒過的修正任務（PR #275），問題為 CI lint 失敗與與 main 衝突，均屬實作缺陷，非需求不清或架構阻斷，可修到好。
- 累計 7 次退回，但每次失敗原因具體（lint、build、衝突），非模型能力或範圍過大，適合由 lead 裁決續做修到好。
- 從最新 main 重開分支可避免繼續與 main 衝突，提高修正成功率。

證據：
- `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --oneline` → `6010c009 OMMD-WATCH: SA-126 litellm 資料庫錯誤持續，狀態未變`
- `ls handoff/archive | grep SA-096` → (無檔案)

**裁決完成：** 2026-12-17

**Done：** PR #275（SA-096-swe-20261604）已於 2026-12-17 23:33 合入 main，本單結案（coordinator 依合併事實補記）。
