**Task ID:** PR-947-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-359 的 PR #947（swe 分支 `SA-359-swe-20262576`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c1161e31a27aaf9dd8df5b3ab31cf2e4dbe5bd25
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-947/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-359 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-359-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-947/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-947/PR.part-01.diff | 2295／48 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-947/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-947/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c1161e31a27aaf9dd8df5b3ab31cf2e4dbe5bd25`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-947-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c1161e31a27aaf9dd8df5b3ab31cf2e4dbe5bd25
**Review：** PASS

摘要：SA-359（PR #947，head c1161e31a27aaf9dd8df5b3ab31cf2e4dbe5bd25）實作 REQ-319 第一批（FR-319-01～08、10～12、14）：oh-my-moda-mcp 新增 HTTP/Streamable HTTP 傳輸（http.rs 與 http/{response,sse,headers,session,error}、transport 做 stdio／HTTP 分派）、oh-my-moda-model 新增 MCP 用 client builder（只跟隨同來源 307／308、關閉 referer）、client.rs 改以 Transport 介面存取連線，並補上 CLI 層與傳輸層整合測試。全部 diff 已逐段讀完；驗收對照（AC-319-01／02／03／04／05／06／07／08／10／11／12／14）在 sa359_mcp_http（mcp 與 cli）與 sa359_support 內皆有對應測試，d207、mcp_session_test、stdio_client_test 已改為新行為；usage.md 與 docs/notes/swe/SA-359.md 已同步說明。未涵蓋項目（FR-319-09 逾時／閒置、FR-319-13 健康檢查、allowedMcpServers 允許清單、互動模式未核准、AC-319-11 記憶體量測）於 PR 說明與 SA-359 筆記中照實列為 1b／後續批次，非本單缺陷。未發現可重現的正確性缺陷、吞掉的錯誤、刪除的既有行為、與任務無關的改動、備份／暫存檔、巢狀重複目錄、crates/ 外的 .rs 或憑證；CI 在同一 head 已顯示相關測試組 PASS。

**備註：**
- `read_capped` 以 chunk 邊界計算 16 MB 上限，極端情況下實際讀取可能略超一個 chunk，不影響本單判定。
- 一次 `ommd -p` 對 HTTP 伺服器送出兩次 `tools/list` 為觀察到的現有行為，本單未查證亦未修改，已記於 SA-359 筆記。
