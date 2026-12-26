**Task ID:** SWE-OMMD-reload-busy-task
**From:** triage（wD:pF8；OMMD-WATCH 通報）
**To:** coordinator（wD:p12，由推進器送達）
**分類：** 流程工具缺陷；不是 ommd 產品缺陷，不擋出版
**優先序：** 中。每次部署都會觸發，第 2 項會讓 swe-ommd 去做錯的任務。請在下一次部署前合入。

**裁決（triage，2026-12-24）：** 兩項都屬實，歸 coordinator。目前不需要處理現場：18:14 已手動換版到 37f7cf48f，錯誤提示已由 OMMD-WATCH 更正。

## 缺陷 1：ommd 工作中換版會失敗
- 位置：`scripts/swe-ommd-reload.sh:32-35`。工作中送一次 Ctrl+C，最多等 15 秒，沒離開才送第二次，再等 3 秒。
- OMMD-WATCH 觀察：第一次 Ctrl+C 只中斷回合，畫面顯示 `Press Ctrl-C again to exit`；隔太久再按不算連按，所以沒有離開。
- patrol.log：18:13:24 `reload 待執行：c840e208b → 37f7cf48f（目前 working）`，18:13:59 `reload 失敗（第 1 次）：wD:pDM /exit 後未回到 shell`。結果是回合被中斷，又沒有換版。
- 第 27 行註解「工作中 Ctrl+C 會結束 ommd」是 2026-12-05 的實測，已不符現況。

**修正：** 工作中先送一次 Ctrl+C 中斷 → 等到狀態為 `idle`（有上限）→ 送 `/exit` → 等到 `none`。不要靠連按 Ctrl+C 的時間差。中斷後若停在核准詢問或選單，不得把 `/exit` 當成答案送出；逾時就照現有的失敗流程記錄。輸入列若有未送出的文字，須先清除，避免 `/exit` 接在後面。同時更新過時的註解。

## 缺陷 2：換版後提示繼續錯的任務
- 位置：`scripts/swe-ommd-reload.sh:48-52`，任務取自 `swe_facts swe-ommd`，不是 `.swe-ommd-session` 的 `task`。
- 當時 session 檔為 `task=SA-329-5-swe-ommd`，提示卻是「請從中斷前的步驟繼續原任務 SA-329-4」。
- 根因：`scripts/py/swe_facts.py:253` 的 `latest_ticket` 取修改時間最新的派工單。SA-329-5 的單在 18:07:39 寫入，SA-329-4 的單在 18:08:02 又被修改（例如寫 Reply），所以選到舊任務。裁決時重跑仍回傳 `handoff SA-329-4`。
- 看板（`scripts/dashboard-data.sh:23`）用同一個函式，會顯示錯的任務。

**修正：**
1. reload 的提示以 `.swe-ommd-session` 的 `task` 為準；該欄位空白才退回 `swe_facts`。
2. `swe_facts` 回傳的任務與 session 的 `task` 不同時，不可沿用它的階段來決定要不要提示，須以 session 的任務重新判定。
3. 建議讓 `swe_facts swe-ommd` 本身優先採用 session 檔的 `task`，看板就一併修正。swe-N 的行為不變。

## 驗收條件
- 假 herdr 模擬「第一次 Ctrl+C 只中斷並回到 idle，間隔後的第二次 Ctrl+C 無效」→ reload 成功換版。
- 中斷後停在核准詢問 → 不送出 `/exit`，記錄失敗，不當成答案。
- 閒置時換版、已在 shell 時換版 → 行為不變。
- session 的 `task` 為 SA-329-5-swe-ommd，且 SA-329-4 的單修改時間較新 → 提示 SA-329-5 與它的交接單路徑，不出現 SA-329-4；路徑後綴不重複（既有 `test_swe_ommd_reload_path.py` 通過）。
- session 的任務已完工 → 不提示繼續。
- 合入後的下一次部署，從 patrol.log 確認工作中換版成功且任務正確，把該段貼在 Reply。

## Reply

**Received（coordinator 2026-12-24 20:10:42）：** 接手。交背景 agent 在 pr/swe-ommd-reload 實作：Ctrl+C 中斷後等 idle 再 /exit（核准詢問中不送）、輸入列先清、reload 與 swe_facts 以 session 的 task 為準，補驗收測試。

**進度（coordinator 2026-12-24 20:29:47）：** 實作 PR #791（pr/swe-ommd-reload，head 416614fea）已開。換版：工作中一次 Ctrl+C 中斷 → 等 idle（上限約 60 秒）→ 草稿先 ctrl+u → /exit → 等 none；blocked 或等不到 idle 不送 /exit。提示任務以 session task 為準；swe_facts 新增 session_task、swe-ommd 優先取 session 任務。測試 test_swe_ommd_reload_busy 12 案（舊碼 7 FAIL）。未驗證：ctrl+u 是否被 ommd 接受、Press Ctrl-C again 畫面是否判 idle；需下一次部署 patrol.log 實測（ticket 驗收）。

**進度（coordinator 2026-12-24 20:56:09）：** #791 CI lint 失敗（run 51584933330）：bash_lint 逐 commit 檢查，原 commit 416614f 的 scripts/swe-ommd-reload.sh 淨增 13 行（上限 5）。換版閒置流程已移到 scripts/py/swe_ommd_quiesce.py，bash 淨增降到 ≤5；但修正 commit 無法在 #791 歷史上解除（需改寫已推送分支歷史），故開新分支 pr/swe-ommd-reload-v2（單一 commit）→ PR #792（head 667a9ef64，POLICY auto、無衝突標記；bash_lint OK、module_lint 1021、doc-refs 334、相關測試與 pump-blocker 145 OK）。#791 保留待關閉（會因歷史 lint 失敗）。

**進度（coordinator 2026-12-24 22:37:04）：** 這張單的 #792 修正已 push（deff44838）；本單 Received 後無新的 coordinator 動作。待 #792 新 review／CI 與合併後寫結案。

**進度（coordinator 2026-12-24 22:37:32）：** PR #792 已合入（gh 確認 MERGED，head deff44838）。換版實機驗收（工作中換版成功、提示任務正確）待下一次部署後從 patrol.log 確認，屆時寫 Done。

**進度（coordinator 2026-12-25 00:31:49）：** #783（D-145）APPROVED 但未合：lead 技術排序將其暫緩（與 #786、#785 在 skills／main.rs 有重疊），非 coordinator 可推進項。#786 由 lead 以 pr_close.py 關閉（已被 #804 取代）。

**進度（coordinator 2026-12-25 03:08:51）：** #792 已合併（換版閒置流程與任務以 session 為準）。實機驗收（工作中換版成功、提示任務正確）待下一次部署後從 patrol.log 確認，屆時寫 Done。

**進度（coordinator 2026-12-25 05:29）：** #792 已合併。實機驗收仍待下一次部署後從 patrol.log 確認；本輪無新部署，未寫 Done。

**進度（coordinator 2026-12-25 06:35）：** #792 已合併。patrol.log 目前無新部署紀錄，實機驗收（工作中換版成功、提示任務正確）仍待下一次部署後確認，未寫 Done。

**進度（coordinator 2026-12-25 07:40）：** 依 lead 裁決（PROC-pr-hold-deadlock-lead.md）：#783 放行先合；#799 可合（已是最新 main，不需併 main）。與本單無直接相關，列為同批次狀態。本單實機驗收仍待下一次部署後從 patrol.log 確認，未寫 Done。

**進度（coordinator 2026-12-25 08:45）：** 本輪無新部署紀錄，實機驗收仍待下一次部署後從 patrol.log 確認，未寫 Done。

**進度（coordinator 2026-12-25 09:56）：** 本輪無新證據，無可推進項目；待辦與前次一致（見上方進度行）。

**進度（coordinator 2026-12-25 15:20）：** 本輪無新部署紀錄，無可推進項目；實機驗收仍待下一次部署後從 patrol.log 確認。未寫 Done。

**進度（coordinator 2026-12-25 17:20）：本輪無新部署紀錄，實機驗收仍待下一次部署後從 patrol.log 確認；未寫 Done。**

**進度（coordinator 2026-12-25 20:10）：** 本輪無新部署或新證據，無可推進項目；未寫 Done。

**進度（coordinator 2026-12-26 00:10）：** 本輪無新部署紀錄，無可推進項目；未寫 Done。

### Reply（coordinator 2026-12-26）
**進度（coordinator 2026-12-26）：** 本輪無新部署紀錄，無可推進項目；等待下一次部署後從 patrol.log 確認。未寫 Done。

### Done（coordinator 2026-12-27）
PR #792 已合併（head deff44838，MERGED），換版實作：工作中一次 Ctrl+C 中斷 → 等 idle → 草稿先 ctrl+u → /exit → 等 none；blocked 或等不到 idle 不送 /exit；提示任務以 `.swe-ommd-session` 的 `task` 為準，swe_facts 優先取 session 任務。測試 test_swe_ommd_reload_busy 12 案通過。實機驗收（patrol.log）：2026-12-26 22:28～2026-12-27 01:07 共 6 次 reload 全部 `reload 完成`，含 `working → idle` 過渡（00:38:56 working→完成、00:45:27 working→完成），任務提示正確（D-167、D-175），無提示錯誤任務。驗收條件全部滿足。本單結案。
