**Task ID:** PR-597-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-100 的 PR #597（swe 分支 `D-100-swe-20262202`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f550c4f1a18dec4cf9cd3db04339a9db191937cb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-100 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-100-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/PR.diff | 264／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-597/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f550c4f1a18dec4cf9cd3db04339a9db191937cb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-597-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f550c4f1a18dec4cf9cd3db04339a9db191937cb
**Review：** FAIL
- D-100｜實作缺陷｜`settings/layer_merge.rs` 的 `overlay_model` 將 endpoint 與 api_key 各自獨立合併：managed 為 `{"name":"x","endpoint":"","api_key":"<組織金鑰>"}`、專案設定檔的 model 含 `endpoint` 時，結果是 managed 金鑰搭配 file 層 endpoint，repo 內容可把組織金鑰導向任意端點。修正前 managed model 整個取代 file 層，沒有這個組合，屬本 PR 引入的安全回歸；`managed_model_object_empty_fields_fall_back_to_file` 還把此行為固定為預期值。lead 已在 handoff/D-100-fix1-swe-20262202.md 裁決 1 要求合入前修正：managed `api_key` 非空而 `endpoint` 空或未給時，結果 endpoint 須為空字串，不得取 file 層。此 head 未含該修正，請依該單 AC 1～4 補修、改測試後重推。

摘要：除上述一項外，未發現其他須退回的問題。permissions 純量鍵逐鍵優先、明確設為預設值、裸字串 model、解析失敗不算有設定、閘門 any-true-wins，經讀碼核對皆符合原單 AC 1～5 與裁決 4；區段覆蓋範圍略增、`layer_keys` 欄位與基準下修，lead 已在 fix1 單接受。`scripts/module-baseline.json` 只下修一筆、移除一筆，沒有放寬。本輪只讀原始碼，未執行測試。

審查當下 swe 正在 worktree 補修（`overlay_model` 與新增的 `read_managed`），這些修改不在此 head 內，本判定不涵蓋，重推後需以新 head 重審。
