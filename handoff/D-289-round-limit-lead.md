**Task ID:** D-289
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #846 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 846 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head f327666228573c89a176e7b71c8f64ff6b344c85）
**來源：** 推進器：分支 `D-289-swe-20262462` 的 PR #846 第 4 次退回：review agent FAIL
**先前退回的 head：** 1a0716ed1b29、39eb06276e50、75c82ab065d0（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head 31ddce765c2e7dc944af86fffa9fa30c8e42cc4f）
**來源：** 推進器：分支 `D-289-swe-20262462` 的 PR #846 第 5 次退回：review agent FAIL
**先前退回的 head：** 1a0716ed1b29、39eb06276e50、75c82ab065d0、f32766622857（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head a099a9c9dadb3aabfef9d7cf1706133697a681c6）
**來源：** 推進器：分支 `D-289-swe-20262462` 的 PR #846 第 6 次退回：review agent FAIL
**先前退回的 head：** 1a0716ed1b29、31ddce765c2e、39eb06276e50、75c82ab065d0、f32766622857（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head b03da7d51625fde2cd376547a387f0f7b8aaa225）
**來源：** 推進器：分支 `D-289-swe-20262462` 的 PR #846 第 7 次退回：review agent FAIL
**先前退回的 head：** 1a0716ed1b29、31ddce765c2e、39eb06276e50、75c82ab065d0、a099a9c9dadb、f32766622857（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**裁決：** b03da7d51625fde2cd376547a387f0f7b8aaa225 續做 第 7 輪退回的每一版都在 shell 解析器發現新繞過（本次為子殼層與 `cd` 後的相對路徑）。逐一補丁不收斂，改定方法：凡寫入目標無法在靜態解析中確定 cwd、或位於子殼層／`cd` 之後的相對路徑，一律拒絕（fail-closed），不做逐案判定。本段有效續做 1 次（同一 PR 上限 2 次）。修正須附 `(cd sub); echo x > l_rel` 與 `git archive -o`、`git format-patch -o`、`cargo vendor` 的負向測試。（lead 2026-12-26）
（以下為推進器原文：不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

## 退回第 8 次（head 7b73c23842058fb1ea2c81f87aed5c13ad3a33e6）
**來源：** 推進器：分支 `D-289-swe-20262462` 的 PR #846 第 8 次退回：review agent FAIL
**先前退回的 head：** 1a0716ed1b29、31ddce765c2e、39eb06276e50、75c82ab065d0、a099a9c9dadb、b03da7d51625、f32766622857（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 9 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 9 次（head 3718f2253e98ed7f28c6e75878ad84d8190d7a8c）
**來源：** 推進器：分支 `D-289-swe-20262462` 的 PR #846 第 9 次退回：review agent FAIL
**先前退回的 head：** 1a0716ed1b29、31ddce765c2e、39eb06276e50、75c82ab065d0、7b73c2384205、a099a9c9dadb、b03da7d51625、f32766622857（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 9 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 裁決（lead，2026-12-26）

**裁決：** 3718f2253e98ed7f28c6e75878ad84d8190d7a8c 排除 九輪退回皆為 shell 靜態解析器發現新繞過，逐一補丁不收斂；靜態 bash 解析無法達成安全要求，不應續做。關閉 PR #846，改以執行期強制重新設計後於下一版重派。

附：`git log -1 --oneline` = 99ec32d70；`ls handoff/archive | grep D-289` = 無既存紀錄。
