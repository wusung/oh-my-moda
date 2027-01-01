**Task ID:** PR-1147-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-387 的 PR #1147（swe 分支 `D-387-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f633fc7e58a8523ee332977546ebafc8a8c42ba2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-387 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-387-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/PR.diff | 314／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f633fc7e58a8523ee332977546ebafc8a8c42ba2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1147-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f633fc7e58a8523ee332977546ebafc8a8c42ba2
**Review：** PASS

D-387（PR #1147）：`--permission-prompts auto` 不再核准關鍵路徑刪除。`loop_/permission_request.rs` `ask_user` 第一分支由 `approved.always_ask` 改為 `!self.hook_may_approve(call, approved.as_ref())`；`may_approve` 對 `ToolClass::Guarded { hit: CriticalRemoval }`、`AlwaysAsk` 與 `loss.always_ask` 傳回 false，故工作目錄等關鍵刪除改由使用者或 `--permission-prompt-tool` 核准，與 hook 的 `hook_may_approve` 共用同一條界線；一般刪除仍落入 `answer_prompt`，由 `auto` 直接核准；`UnknownRemoval` 未列入排除清單，行為不變。四項驗收條件均達成。

新增 `d387_auto_prompts.rs` 實際執行 `rm -rf`，`Case::new` 已斷言刪除目標與 `HOME` 都在測試暫存目錄內；涵蓋 flag、設定檔 `auto`、核准工具 allow/deny、互動 y/n、PreToolUse ask、PreToolUse/PermissionRequest `updatedInput` 改寫六個案例，對照組皆用子目錄一般刪除，驗證「一般刪除仍由 auto 核准」。`d183_approver.py` 僅增 `APPROVER_BEHAVIOR`（預設 `allow`），既有行為不變。`main.rs` 註冊 `d387_auto_prompts`，並補 `sa369_catalog`（字母序）與 `// dXXX`/`// saXXX` 佔位符，皆為併入 main 解決合併衝突與 TESTLIST 規範，非無關功能改動。PR 合併單未引用特定 REQ，判定以 D-387-merge-platform.md 之 AC 為依據，並參閱 REQ-043／REQ-153／REQ-289 關於 `auto` 與關鍵路徑刪除的語意，未發現衝突。

CI 報出的 `concurrent_enroll_and_exit_cleanup_share_root_without_stale_files` NEWFAIL 與本任務無關（active_registry 與 main 完全相同），合併單已於同 head 以 quick_test QUICK PASS 重新驗證，不列為 FAIL 理由；CI 之 build／test／lint 由腳本另行判定，本審查不自行執行。

**備註：**
- docs/usage.md:4867 的 private-key 疑似憑證為既存內容，本 PR diff 僅動第 114～117 行，未碰到該行，不列入判定。
- 本審查僅執行 Read／Grep／Glob，未自行編譯或執行測試；程式碼與測試邏輯係靜態核對。
