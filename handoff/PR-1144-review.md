**Task ID:** PR-1144-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-396 的 PR #1144（swe 分支 `SA-396-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** eca0b4486dc2d964d9dac7af5a51bb16714d6772
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-396 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-396-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/PR.part-02.diff | 2397／304 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `eca0b4486dc2d964d9dac7af5a51bb16714d6772`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1144-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** eca0b4486dc2d964d9dac7af5a51bb16714d6772
**Review：** PASS

SA-396（PR #1144，head eca0b4486）：互動輸入列游標移動與行內編輯。已全部讀完 checks.md、files.txt、合併單與三份 diff（2397 新增／304 刪除），並對照 REQ-335（REQ-335-input-cursor-editing.md）與 PM/SA 裁決文件（SA-396-SA-397-input-editing-sa.md）。本 PR 對應 REQ-335 的 PR (a) 範圍（游標、按鍵、字元寬度、捲動、佔位符）；刪除紀錄（Ctrl+Y／Alt+Y）、復原（Ctrl+_）與中日文詞典斷詞屬 SA-398（PR (b)），不在此 PR，故不列為未達成的驗收條件。驗收條件 AC-335-01／02／03／04／05／06／07／10／11／12／13／14／15／16／17／18 的對應端對端測試（sa396_keys/rows/paste/turn/field）與 ui/cli 單元測試，在同一 head 的 CI 中已顯示通過（ui --lib 134、cli --lib 327、sa396_ 21、sa201_ 11），不以「測試可能失敗」列為 FAIL 理由。未發現可重現的正確性缺陷、刪除既有行為、與任務無關的改動、scripts／hooks／備份暫存檔、巢狀重複目錄、crates/ 外的 .rs、新增憑證，或合併衝突標記。

**備註：**
- docs/usage.md:4849 的「private-key」憑證疑慮係預先存在，本 PR 三個 hunks 未碰到該行，不算本 PR 問題。
- oh-my-moda-ui/Cargo.toml 新增 unicode-segmentation／unicode-width 為一般版本指定而非 { workspace = true }；編譯正常，僅留意與既有寫法一致性。
- bytes.rs 匯入了未使用的 Fed，僅為編譯警告，非缺陷。
- 中文斷詞目前退為「每個漢字一個單字」（line_editor/words.rs），符合 OQ-1 裁決的退回方案；詞典元件由 Lead 評估。
