**Task ID:** PR-704-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-314 的 PR #704（swe 分支 `SA-314-swe-20262314`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 21be7b249fe01bbe18846c7bda4c360a291c1af5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-704/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-314 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-314-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-704/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-704/PR.part-01.diff | 2149／50 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-704/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-704/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `21be7b249fe01bbe18846c7bda4c360a291c1af5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-704-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 21be7b249fe01bbe18846c7bda4c360a291c1af5
**Review：** PASS

摘要：已讀完兩份 diff，對照 REQ-294 的 Bash 部分（FR-294-01～03、07～09，AC-294-01～06、09～13），實作與測試相符，沒有發現阻擋合併的缺陷。MCP（FR-294-04、05）與 Read（FR-294-06）屬 SA-315、SA-313，不在本 PR。本次為靜態審查，沒有執行測試。

權限：免核准只限 `read`、`grep`，且解析後須為自己存檔目錄內的一般檔案；deny、ask 與設定無法解析時都不豁免，受保護路徑的既有判定沒有被改寬。刪除：只刪符合 ommd 命名的一般檔案，不跟隨符號連結。

訊號處理：`child_registry.rs` 只在訊號為預設處置時安裝清理，曾懷疑被本 PR 的處理函式擋掉。查證後，互動與 `-p` 都先等 MCP server 啟動，才由 `attach_history` 安裝本 PR 的處理函式，訊號會依序交回 MCP 的清理。此結論依賴該順序，日後若改為延後啟動 MCP，須一併調整。

非阻擋建議：`output.rs` 的 `untruncated()` 註解寫「不截斷」，但工作檔只保留每個串流的前 64 MiB，不經 agent 的呼叫（例如 `/run`）超過時會被截斷且沒有提示。建議後續補上提示或修正註解。
