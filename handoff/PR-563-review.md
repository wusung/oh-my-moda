**Task ID:** PR-563-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-252 的 PR #563（swe 分支 `SA-252-swe-20262131`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6bb976b76a124938f011579884742988b33fb574
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-563/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-252 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-252-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-563/PR.diff | 281／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-563/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-563/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6bb976b76a124938f011579884742988b33fb574`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-563-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6bb976b76a124938f011579884742988b33fb574
**Review：** PASS

SA-252：diff 共 5 檔 281 行，全部讀完。自動檢查無例外（無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變動、無資源／策略路徑、無憑證）；docs/notes/swe/SA-252.md 為本任務 swe 筆記，屬任務相關。

與 REQ-242 對齊：agent.rs 在 system_prompt_parts 的 `if !self.bare` 區塊內呼叫 system_prompt_segment（--bare 略過，與註解一致）；code_conventions.rs → code_conventions/mod.rs 並新增 pub mod prompt；prompt.rs 產生系統提示片段，內容包含遵循偵測慣例（FR-242-01）、不自動重格式化（FR-242-02）、偵測不明確時顯示 "unclear" 並提示先詢問使用者（FR-242-03）；偵測限於 20 個檔案與 5 秒 git 上限（NFR-242-01），以眾數彙總（NFR-242-02）。測試模組已在 prompt.rs 以 #[cfg(test)] mod tests 註冊，且 prompt/tests.rs 夾具（fn add / fn add_numbers，2 空格）與 detect_function_naming 僅比對 `fn <name>(` 的文件化契約一致；斷言 "2 spaces"、"snake_case"、"Do not automatically reformat"、"ask the user" 均可通過；無檔案時顯示 unclear 並詢問使用者；30 檔取樣上限 20 亦通過。

AC-242-01／02／03 皆覆蓋。main 上預先存在的 6 個 auth 環境變數測試失敗與本改動無關，非本任務缺陷。無需退回，建議 PASS。
