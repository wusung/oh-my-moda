**Task ID:** PR-1035-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-030 的 PR #1035（swe 分支 `SA-030-swe-20262692`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ba02026548c7cacc746d42ae716cca103d86df52
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1035/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-030 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-030-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1035/PR.diff | 752／42 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1035/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1035/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ba02026548c7cacc746d42ae716cca103d86df52`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1035-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ba02026548c7cacc746d42ae716cca103d86df52
**Review：** PASS

SA-030（PR #1035）實作 REQ-030 第 2 部分：`--system-prompt`／`--system-prompt-file` 取代整個系統提示，取代時 CLAUDE.md、技能清單、環境資訊（不查 git）、MCP 說明與輸出風格改放以 `<system-reminder>` 包住的第一則使用者訊息；`--bare` 併用時只送取代文字；子代理不受影響；四個旗標重複指定時各取最後一個；未加任何旗標時請求內容不變。files.txt 列出的 22 個檔皆在審查範圍內（docs 與 crates/ 產品碼及測試），無 scripts／hooks／.claude／.github／AGENTS.md 改動、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無憑證，與 checks.md 自動檢查一致。

與 REQ-030 驗收條件逐條對照：AC-030-01～AC-030-22 均有對應測試覆蓋（system_prompt_parts/tests.rs、mcp_refresh/tests.rs、args/tests.rs 新增單元測試；sa030_system_prompt_replace.rs 新增整合測試，並已登記於 tests/it/main.rs）。head ba0202654 CI 已回報：oh-my-moda-cli sa030_ 22 過 0 失敗、oh-my-moda-agent --lib 1375 過 0 失敗，並與 sa202/sa351/sa347/sa035 回歸測試全過；未加旗標與僅 `--append-system-prompt` 的路徑未改變現有行為。

未發現可重現的缺陷（無輸入／狀態→錯誤結果的 file:line）、未達成的驗收條件、安全或資料遺失問題，或會讓流程腳本讀錯的文件內容（如合併衝突標記）。

**備註：**
- `--system-prompt X --system-prompt-file empty.txt` 併用時，實作保留 `X`（空檔案視為未給，文字優先），與合併單「空檔案代表取代成空」的文字不完全一致；該行為已在 args/tests.rs `system_prompt_file_empty_with_text_keeps_text` 明定並隨 CI 通過，屬設計取捨，不列為 FAIL，建議下次修訂統一文件說明。
- oh-my-moda-cli 整合測試整套（含新增 sa030_system_prompt_replace.rs）於本 PR CI 執行；head 端已見的 cli --lib 與 sa030_ 單元結果皆綠，審查未以「測試可能失敗」作 FAIL 理由。
