**Task ID:** PR-412-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-021 的 PR #412（swe 分支 `D-021-swe-20261870`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9496edeb17994131a36c20612752eed20cf7add4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-412/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-021 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-021-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-412/PR.diff | 148／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-412/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-412/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9496edeb17994131a36c20612752eed20cf7add4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-412-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9496edeb17994131a36c20612752eed20cf7add4
**Review：** PASS

判定：PASS。PR #412（D-021-swe-20261870）經 PR.diff 全文與驗收條件核對後通過。

檢查項目：自動檢查列表（checks.md）各項皆無異常——無 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、未碰觸 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑、無憑證；diff 中的 4 個檔案與 commit 訊息一致，無與任務無關的改動。

REQ 與驗收條件：本 PR 以 FR-174-05／FR-174-13／FR-175-10 為依據（無 REQ- 編號，故未另行檢索需求檔）。settings.rs 將 parse_fallback_model_flag 收斂為純 parse-stage（逗號分割、trim、空值／非字串捨棄、依序去重、上限 3、"default" 展開），空值回傳 None，移除 filter-stage 政策過濾與其警告；setup.rs 僅於 filter stage 呼叫 filter_fallback_chain 一次，全部被模型政策剔除時 fallback_model = None 且僅發單一「模型政策移除」警告，parse-stage 空值則保留 settings 鏈，符合 FR-174-05 與 FR-174-13／FR-175-10。

正確性：簽章相符（settings.rs 兩參數版與 setup.rs 呼叫一致；oh_my_moda_config::model_policy::filter_fallback_chain 為 pub，簽章 (&[String], &ModelPolicy) → (Vec<String>, usize) 可被 cli 呼叫），無遺漏的舊簽章呼叫站點。未發現邏輯錯誤、對使用者輸入的 unwrap、被吞掉的錯誤、已刪除的既有行為（政策過濾僅遷移階段，行為保留）或資安問題。

測試：cli/tests.rs 新增 d021_fallback_model_all_excluded_is_unset_single_warning，settings/tests.rs 新增 parse stage 不查詢政策與全空值為 None 兩測試，皆與驗收條件（全部被剔除→未設且單一警告；parse-stage 空值→保留 settings 鏈）對應。

結論：建議 PASS，platform 以 merge commit 合併入 main。
