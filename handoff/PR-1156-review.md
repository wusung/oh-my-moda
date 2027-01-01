**Task ID:** PR-1156-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-304-b1 的 PR #1156（swe 分支 `SA-304-b1-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b098745bbb0ded3a4095f183f483126d59d4c5af
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1156/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-304-b1 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-304-b1-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1156/PR.diff | 520／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1156/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1156/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b098745bbb0ded3a4095f183f483126d59d4c5af`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1156-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b098745bbb0ded3a4095f183f483126d59d4c5af
**Review：** PASS

本 PR 只新增 `ui/src/picker` 與模組宣告、`unicode-width` 相依，未接到任何命令，未刪改既有行為。已對照 REQ-286 FR-286-01～04 的元件層要求（循環、`Ctrl+P`／`Ctrl+N`、`Ctrl+C` 兩次、`Esc` 一次、目前值、捲動）與 design.md §4.2、T1～T4，未發現阻擋合併的缺陷。審查方式為讀 diff，未自行執行測試。

**備註：**
- `picker/text.rs:559`、`:572`：寬度逐字元加總，`⚠️`（U+26A0 U+FE0F）算 1 欄；以 emoji 樣式顯示的終端佔 2 欄，含這類序列的外部文字可能超出 `width`。T3 測試未涵蓋此類字元。建議 B2 接線前改為以字串或 grapheme 量寬。
- `picker/text.rs:548`：U+200E、U+200F、U+061C 等方向標記未換成空白（已處理 U+202A～202E、U+2066～2069）。
- `picker/keys.rs:106`：bracketed paste 的結束標記若落在下一次讀取，下一批位元組中的換行會被當成 `Enter`。B2 接讀取端時需與序列分段一併處理（Lead 紀錄目前只提到誤判 `Esc`）。
- `picker/keys.rs:97`：`ESC` 後接一般字元（例：Alt+S）會解成 `Esc` 加該字元，選單因此關閉。
- `picker/screen.rs:363-367`：有分頁列且高度為 2 時，清單列被 `truncate` 裁掉，與 `:346` 註解「清單至少保留一列」不符；測試只驗高度 ≥4。
