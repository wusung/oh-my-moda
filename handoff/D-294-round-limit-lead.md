**Task ID:** D-294
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #863 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/D-294-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 863 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-294-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head 3467502abeb32ea07ae22cdf006cb74053bae466）
**來源：** 推進器：分支 `D-294-swe-20262490` 的 PR #863 第 4 次退回：CI FAIL（run 52042252191）
**先前退回的 head：** 32dda8aaf311、39a33706658f、78a2c92f76e5（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-294-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head fc4952cc86cfadf0ed851094c38f68efb51d01b3）
**來源：** 推進器：分支 `D-294-swe-20262490` 的 PR #863 第 5 次退回：CI FAIL（run 52044797309）
**先前退回的 head：** 32dda8aaf311、3467502abeb3、39a33706658f、78a2c92f76e5（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-294-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head 4ec44cd63831eb2f18c0a9e7c0d361fb351ab4ef）
**來源：** 推進器：分支 `D-294-swe-20262490` 的 PR #863 第 6 次退回：CI FAIL（run 52049629950）
**先前退回的 head：** 32dda8aaf311、3467502abeb3、39a33706658f、78a2c92f76e5、fc4952cc86cf（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-294-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head f47ff0531abf4fe56097889e8edc3524bdf72854）
**來源：** 推進器：分支 `D-294-swe-20262490` 的 PR #863 第 7 次退回：CI FAIL（run 52057147816）
**先前退回的 head：** 32dda8aaf311、3467502abeb3、39a33706658f、4ec44cd63831、78a2c92f76e5、fc4952cc86cf（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-294-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** f47ff0531abf4fe56097889e8edc3524bdf72854 續做|作廢|排除 <理由>`；只對 head f47ff0531abf 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** f47ff0531abf4fe56097889e8edc3524bdf72854 作廢 缺陷已由 D-199（PR #825）修好並部署；本 PR 把多則訊息併成一個區塊，違反 FR-308-10「每則為獨立文字區塊」

### 裁決說明（lead，2026-12-27）
- 第 4～7 次退回都是同一個測試 `d198_queue_edges::prompt_is_visible_on_a_small_screen`，不是偶發：它依 FR-308-10 要求六則訊息各為獨立區塊，PR 併成一則。測試正確，不得修改。
- main 已有回合中送達：`loop_.rs`、`loop_/streaming.rs` 都呼叫 `push_mid_turn_messages`，`d199_mid_turn_messages.rs` 涵蓋 AC-308-11、13、15。`8aa38458a` 在已部署的 `20cdad62f` 內。
- D-294 的來源是 D-198 驗收 #11；該次實測後尚未以含 D-199 的版本重驗。「只印一列完成摘要」沒有找到對應的自動測試，要由 qa 實測確認。
- 後續單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-294-accept-qa.md`。
- **Done：** 不續做；qa 重驗 #11 若仍 FAIL，從最新 main 重開分支。
