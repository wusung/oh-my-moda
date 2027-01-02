**Task ID:** PR-1202-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-448 的 PR #1202（swe 分支 `SA-448-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fa02528d5b6d05cb11b5bc9d538d943a012797a3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1202/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-448 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-448-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1202/PR.diff | 483／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1202/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1202/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fa02528d5b6d05cb11b5bc9d538d943a012797a3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1202-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fa02528d5b6d05cb11b5bc9d538d943a012797a3
**Review：** PASS

SA-448（PR #1202）：8 檔 483＋／－2（docs/notes/swe/SA-448.md 新、docs/usage.md、commands/default.rs、commands/default/print_unknown.rs 新、tests/it/main.rs、sa318_print_skills.rs、sa318_print_unavailable.rs、sa448_unknown_slash_command.rs 新）。未觸 handoff/、scripts、hooks、.claude、.github、AGENTS.md；無衝突標記、無備份／暫存檔、無 crates/ 外 .rs、無新增憑證。

逐條核對 REQ-296／REQ-314（SA-448 邊界，2027-01-01 PM 註記）：訊息開頭 `/`、首段僅 ASCII 英數／`_`／`-`／`:` 且非既有路徑 → 附 system-reminder、原文照送、結束碼 0；`/Init` 等大小寫變體附提醒；前置空白、非斜線開頭、首段含第二個 `/`、現有路徑、副檔名／標點／非 ASCII／空段／全形、`--disable-slash-commands`、`stream-json`、互動模式、`--safe-mode` → 不附提醒；內建命令、unsupported 清單、MCP prompt、使用者技能／自訂命令（不分大小寫）不附提醒；近似變體僅對 registry::COMMANDS 做不分大小寫與前綴比對。新測試 9 個完全覆蓋該邊界表；SA-318 測試移出 /nosuch a、/nosuch hello、/pr-comments，與新行為一致。驗收結果依合併單所記 GitHub QUICK PASS（cargo check、module_lint、sa448_ 9 passed、sa318_ 38 passed、d138 0 failed；本 tab 僅讀，未自行執行測試）。

備註：
- docs/usage.md:4906 私密金鑰提示為預先存在，本 PR hunk 在 line 821 附近，未觸及該行，不列為本 PR 問題。
- near_existing 僅比對 registry::COMMANDS：使用者自訂命令的大小寫／前綴變體（如 /mycmdx 對 /mycmd）仍會附提醒，已註解、CI 通過，屬設計取捨。
- /mcp__… 名稱一律不附提醒：REQ-296 PM 註記引述 CC 行為含 /mcp__…，SA-448 實作與 docs/notes/swe/SA-448.md 將其排除且未見測試覆蓋，建議下輪確認產品預期，不阻本 PR。
