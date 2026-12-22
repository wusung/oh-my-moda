**Task ID:** PR-472-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 OMMD-UTF8-ERROR 的 PR #472（swe 分支 `OMMD-UTF8-ERROR-swe-20261932`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2bda83212f7d0ee9e41b2e5d03abb31b8867555f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-472/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| OMMD-UTF8-ERROR | /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-472/PR.diff | 143／22 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-472/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-472/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2bda83212f7d0ee9e41b2e5d03abb31b8867555f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-472-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2bda83212f7d0ee9e41b2e5d03abb31b8867555f
**Review：** PASS

OMMD-UTF8-ERROR：改動逐條對應 PM Redo 範圍（docs/acceptance/OMMD-UTF8-ERROR.md 第 39–43 列）。(1) `search_bytes` 以 `String::from_utf8_lossy` 解碼後逐列比對，Latin-1 檔可命中；(2) `nul_offset` 只對含 NUL 的檔判定為二進位：目錄遞迴時靜默略過，明確指定單一檔時回空 matches 並附 `notes`；(3) 目錄遞迴中 walkdir 錯誤與讀檔錯誤記入 `errors`，不中斷整次查詢、也不吞錯；明確指定的單一檔讀不到時回錯，與 ripgrep 對明確路徑的行為一致，不違反「單一檔失敗不讓整次失敗」的意旨；(4) 4 個新測試涵蓋 good.txt＋Latin-1 命中、二進位略過、二進位 note、不可讀檔記入 errors（root 時跳過）。`matches` 輸出格式不變，`errors`／`notes` 只在非空時出現，向後相容。新程式碼對使用者輸入沒有 unwrap／panic；unwrap 只出現在測試裡。`Value` 已在 grep.rs 第 4 行 import，`matches_of` 已存在於 tests.rs 第 8 行。docs/notes/swe/OMMD-UTF8-ERROR.md 是本任務的 swe 筆記，屬相關改動。沒有改 scripts／hooks，沒有備份檔、巢狀目錄或憑證。非阻擋觀察：NUL 判定掃描整個檔，ripgrep 只看開頭緩衝區，所以後段含 NUL 的大型文字檔會整檔略過；整檔讀進記憶體是既有行為。QA 重驗時請注意：PR 已說明 bad.txt 含 NUL，3b 會得到空 matches＋binary note；加驗 Latin-1 時需另用不含 NUL 的檔。
