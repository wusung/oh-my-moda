**Task ID:** PR-1176-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-411 的 PR #1176（swe 分支 `D-411-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d76d9f9e0a2d753cac729353dc26c2411e9c412e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-411 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-411-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/PR.diff | 489／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d76d9f9e0a2d753cac729353dc26c2411e9c412e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1176-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d76d9f9e0a2d753cac729353dc26c2411e9c412e
**Review：** PASS

本單只有一個任務 D-411，無 FAIL 清單。判定如下：

已讀完 checks.md、files.txt、D-411 合併單與完整 PR.diff（12 檔，+489／−2）。PR 未引用 REQ 編號（REQ-411 為 SA-438 旁路免責，與本 PR 無關）。實作方面：新增 oh-my-moda-model/src/model_gate.rs；anthropic、moda、chat_completions 三個用戶端的 generate 均在組出請求內容、解析金鑰與重試之前呼叫 gate；單一 gate 建立點位於 model_access.rs，注入 anthropic_with、moda_with_model 與 custom::build，涵蓋所有模型用戶端建立端。比對名稱涵蓋使用者選名、modelOverrides 改寫後的實際 ID，以及 moda/ 前綴的兩個方向；封鎖時回錯並含 "deniedModels"，不重試，不進入 5xx 備援。與 docs/notes/swe/D-411.md 設計說明及 usage.md 新增說明一致；合併單列出的繞過路徑（modelOverrides、auto 模式分類器、safeguard 替代模型、模型清單失敗後的代理、--continue 時代理已刪除、備援模型的 moda/ 前綴、子代理模型別名）皆有對應測試，每個入口跑兩次只換封鎖名稱。

規則自檢：未碰 scripts／hooks／.claude／.github／AGENTS.md；無資源類／策略面路徑；無巢狀重複目錄、備份暫存檔、衝突標記；crates/ 外僅 docs/notes/swe/D-411.md 與 docs/usage.md 兩檔；無實際憑證（usage.md:4865 僅是客製金鑰環境變數的文件說明，非本 PR 新增）；模組與測試行數皆在 AGENTS.md 上限，tests/it/main.rs 註冊依字母序。CI 以 PR 回報為準：model --lib 214 項（run 53070412208）、agent --lib 1743 項（run 53070670694）、cli d411_ 13 項（run 53071025107）全過；本地 patrol.log 無此 head 的 CI 記錄，無法獨立再驗。

**備註：**
- PR 未引用 REQ 編號；實作對應 REQ-175 FR-175-05／06（PM 2027-01-01 修訂）：deniedModels 須在請求送出前單一把關，比對邏輯模型名與 modelOverrides 實際名，任一命中即封鎖；可視為 D-411 對 REQ-175 封鎖面的落點。
- 推測性風險，未列為 FAIL（PR 回報該頭 CI d411_ 13 項已 PASS）：tests/it/d411_model_gate.rs 的 d411_safeguard_alternative（target "Opus 5"，實際送出 "Opus 5.5"）與 d411_fallback_with_the_moda_prefix（target "m1"，實際送出 "moda/m1"）以 case.target 計斷言；若 CI 未實際綠燈這兩項，denied 為非目標名時第二個迴圈的 sent(target) 會為 0 而斷言落空。建議 swe 複核這兩項測試的 target 與實際送出名是否一致。
- 懷疑點已排除：main.rs `mod d217_support;` 解析為 tests/it/d217_support/mod.rs（目錄形式），於 PR head worktree 確認存在，非缺失模組。
