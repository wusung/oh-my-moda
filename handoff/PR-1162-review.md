**Task ID:** PR-1162-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-422 的 PR #1162（swe 分支 `D-422-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0a9785f7e3887b045be636ff1b0d22479c4de0ac
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1162/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-422 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-422-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1162/PR.diff | 393／24 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1162/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1162/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0a9785f7e3887b045be636ff1b0d22479c4de0ac`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1162-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0a9785f7e3887b045be636ff1b0d22479c4de0ac
**Review：** PASS

判定摘要：PR #1162（D-422，單一任務）head 0a9785f7e3887b045be636ff1b0d22479c4de0ac 已與 main 重新合併並解決 tests/it/main.rs 衝突；diff 12 檔（+393/−24），皆屬任務說明範圍：git 查詢非同步化、逾時與中斷可行、系統提示測試用路徑保留同步行為、新增 d422_slow_git 整合測試與 docs 說明。未碰到 scripts／hooks／.claude／.github／AGENTS.md、無備份／暫存檔、無巢狀重複目錄、無合併衝突標記、無 crates/ 外不會編譯的 .rs、無憑證。

驗收條件逐項確認：
- git 狀態查詢不再擋住中斷：new_loop 改用 prompt_probe().await，環境段落與程式碼慣例皆走非同步；git 以 tokio 執行、process_group(0)、kill_on_drop，TreeGuard 丟棄時 kill 整個行程群組（environment_injection/probe.rs、tool/bash/proc_group.rs）。
- `-p` 收到 SIGINT／SIGTERM、互動模式按 Esc 立刻中斷，git 與它啟動的子行程一起停止：新測試 d422_signals_end_print_mode_and_the_git_processes、d422_esc_interrupts_the_turn_and_the_next_message_works 涵蓋；本機 quick_test `d422_` 四項 PASS（run 53117642512，見 D-422 合併單）。
- 分支與工作樹狀態合計超過 10 秒仍照常送出請求，系統提示寫明 git 狀態無法取得：fill_git 共用一個 10s deadline，逾時寫入 `- git: status unavailable (git did not respond within 10s)`（environment_injection/probe.rs）。
- git 正常時系統提示內容不變：正常路徑僅改為非同步取得同等資訊；render 格式 `- git: branch main (clean)\n` 與新測試斷言相符（environment_injection.rs render、代碼慣例 prompt.rs）。

對應 REQ-109 FR-109-10／AC-109-09：訊號中斷時 hook 執行 0 次、行程結束、無殘留子行程（新測試 d422_*）。FR-109-13「hook 執行期間可送下一句」未於本 PR 測試，不作此判定依據。

未發現可重現的正確性缺陷：repo_git 的 Plan／Check 重構僅將既有同步 runs_programs 查詢暴露為非同步呼叫端自行執行的 Plan，sync command_at 行為不變；names_program 無法取得時視為 true（保守），與既有語義一致；代碼慣例 ls-files 改非同步仍維持原 5 秒上限。

備註：
- PR.diff 審查素材在 repo_git.rs hunk 結尾被截斷（`Some(0) => {` 之後直接接下一個 `diff --git`），已以分支 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-422-swe-20262792 的 repo_git.rs 補齊驗證，內容與 diff 其餘段一致；不影響判定。
- checks.md 列出的 docs/usage.md:4876「疑似憑證」為既有環境變數說明文（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE），非本 PR 改動行，屬自動檢查誤報，不列為問題。
- CI 全套測試與 merge-guard 由平台腳本另判；本判定僅以審查素材與本機 quick_test PASS 做實體確認。
