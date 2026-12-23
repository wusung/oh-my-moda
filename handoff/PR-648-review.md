**Task ID:** PR-648-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-156 的 PR #648（swe 分支 `D-156-swe-20262258`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 00ea0f637c220fe1f94d57911b768cd262a261f6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-648/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-156 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-156-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-648/PR.diff | 196／24 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-648/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-648/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `00ea0f637c220fe1f94d57911b768cd262a261f6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-648-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 00ea0f637c220fe1f94d57911b768cd262a261f6
**Review：** PASS

摘要（D-156，讀碼審查，未執行測試）：訊號由同一個 SignalTrap 從 turn 開始接管到 Interrupt hook 結束，清理 turn 時到達的訊號不再被第二次安裝清掉；hook future 先 drop（子程序樹終止），再還原處置、檢查未取出的旗標並重送，還原前後都沒有遺失訊號的空檔。raise 只在處置為忽略時改回預設，其他既有處理函式（例：bottom_bar 的 SIGTERM）照常執行。訊號處理函式仍只設旗標，未改 stdin_gate.rs、esc_watch.rs，符合派工單裁決。

驗收條件：AC1、AC3、AC4 有對應測試，AC1 的測試以固定送訊點或 pre_exec 設定忽略，不依賴負載；AC2 的 200 次與 AC3 的通過結果採 swe 的紀錄，且那 200 次在併入 main 後沒有重跑。正常完成的回合與第一次中斷的流程不變。

不阻擋合併的觀察：筆記分在 docs/notes/swe/ 與 oh-my-moda/docs/notes/swe/ 兩處，原因是兩張派工單指定的路徑不同。REQ-109 現行 FR-109-10（結束中不執行 hook）屬 D-188 範圍，本 PR 未實作，不列為缺陷。
