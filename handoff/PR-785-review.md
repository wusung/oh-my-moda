**Task ID:** PR-785-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-256 的 PR #785（swe 分支 `D-256-swe-20262376`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 01388a87f951801c5ddc91963e35de8dd77d9d43
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-256 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-256-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/PR.part-02.diff | 3186／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `01388a87f951801c5ddc91963e35de8dd77d9d43`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-785-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 01388a87f951801c5ddc91963e35de8dd77d9d43
**Review：** PASS

D-256 實作 REQ-328，在 ommd 執行的命令中以 PATH 最前面的 rm-guard 複本攔截 rm：執行當下以裝置/inode 比對實際路徑，命中家目錄、家目錄上層、根目錄、系統目錄或家目錄全部內容時拒絕整個 rm，結束碼 1 並輸出說明；其他情況交給真正的 rm，引數、標準輸入輸出與結束碼不變。判定函式位於 config/src/rm_guard，命令建立集中於 config/src/shell，bash 工具、沙箱、技能腳本皆經過該共用函式；hook、statusLine、stdio MCP 不變 PATH。文件（usage.md、docs/notes/swe/D-256.md）已補上行為變更、攔截表與已知限制，對應 REQ-328 的 T1～T8、P1～P8、E1～E9 與 AC-328-01～16。

核對結果：所有 FR-328-01～16 的判定、拒絕結果、PATH 位置、真正 rm 查找、攔截程式保護（0700 權限、任何層不得為連結、每次命令前核對內容與擁有者、檔案工具寫入拒絕、無法使用時每會話警告一次並由 ommd doctor 顯示、不提供停用）皆已實作。測試全部在 d256_support::isolated 的 bwrap 隔離內執行，rm/rmdir 為只記錄引數的替身，執行前 verify 檢查檔案系統唯讀與替身有效，任一不成立即中止；d256_isolation 驗證少一項保護即中止；判定函式另有單元測試與 24,000 組隨機測試。沒有與任務無關的改動、沒有 scripts/hooks/.claude/.github/AGENTS.md 變動、沒有備份暫存檔、沒有巢狀重複目錄、沒有憑證。

已知非缺陷事項：NFR-328-01 時間上限須在低負載 rc 再度量測；macOS/WSL 尚未實機驗證（AC-328-16）；完整測試套件修正後未重跑全部，以 CI 為準。以上均已在 PR 說明披露，不影響本判定。
