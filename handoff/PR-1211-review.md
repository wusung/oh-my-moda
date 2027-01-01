**Task ID:** PR-1211-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-327 的 PR #1211（swe 分支 `SA-327-swe-20262907`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0541140793d8e700483e64fb9fb6db46027c1ec0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-327 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/PR.diff | 408／94 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0541140793d8e700483e64fb9fb6db46027c1ec0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1211-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0541140793d8e700483e64fb9fb6db46027c1ec0
**Review：** PASS

摘要：SA-327（PR #1211，head 0541140793d8e700483e64fb9fb6db46027c1ec0）四個 commit 僅改動 crates/oh-my-moda-agent 與 crates/oh-my-moda-config，內容與合併單「改了哪些檔與原因」完全一致：新增 tool/blocking.rs 與其測試，將 read／glob／grep 的同步讀檔搬進阻塞執行緒，並在阻塞執行緒內以 thread_local 還原 read_fence 圍欄與 output_limit 上限；future 被丟棄時 Cancelled 為真並 abort 執行緒工作，work 逐檔檢查後提早結束，panic 回傳工具錯誤且不帶出檔案內容；read／glob／grep／file_access 的 hidden 參數改為 &Arc<HiddenPaths>；loop_/tool_call、loop_/file_gate、loop_/interrupted 增加 call_id 並傳至 tool_started；history/live_turn 用 running HashSet 與 finished HashMap 取代單一 tool_running 旗標，finish_interrupted 依序以 finished 真正結果 → 執行中 RUNNING → 未開始 SKIPPED。四項驗收條件對應的測試（fence_applies_in_the_blocking_thread、long_read_is_still_saved、interrupted_batch_keeps_finished_results；escape_stops_a_search 為 PTY 整合測試，合併單已標註不在本 PR lib 測試範圍、留待下一輪）與 diff 中新增／適配的測試一一對應。REQ-172 FR-172-22（glob/grep 不洩漏外部檔名）在圍欄進入阻塞執行緒後仍能判斷，未放寬。

自動檢查未列出 crates/ 外 .rs、巢狀重複目錄、備份／暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 改動、資源或策略路徑、憑證。未發現可重現的缺陷（無輸入／狀態→錯誤結果的 file:line）、未達成的驗收條件，亦無安全或資料遺失問題，與任務無關的改動，判 PASS。

備註：
- 本單只做只讀審查，合併由 platform 經 pr-merge.sh 或使用者在 GitHub 執行；CI build/test/lint 與 merge-guard 由腳本另判，不在此判定內。
- escape_stops_a_search 為 PTY 整合測試，合併單已標註未實測、留待下一輪，不作為本輪 PASS 與否的條件。
- 三項 lib 測試之 QUICK PASS 結果來自合併單所載 GitHub runner 執行；本輪未重新執行完整 cargo test --workspace。
