**Task ID:** PR-1147-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-387 的 PR #1147（swe 分支 `D-387-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0342baaa02c4041f9f49b85da109e466ad0ae505
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-387 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-387-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/PR.diff | 319／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1147/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0342baaa02c4041f9f49b85da109e466ad0ae505`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1147-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0342baaa02c4041f9f49b85da109e466ad0ae505
**Review：** PASS

D-387（PR #1147）符合全部驗收條件，未發現可重現缺陷：`oh-my-moda/crates/oh-my-moda-agent/src/loop_/permission_request.rs:253-256` 的 `ask_user` 以 `!self.hook_may_approve(call, approved.as_ref())` 取代原先的 `always_ask` 判斷；`hook_may_approve` → `may_approve` 對 `ToolClass::Guarded { hit: CriticalRemoval(_) }` 與 `loss.always_ask` 回 false，對 `UnknownRemoval` 回 true，故關鍵刪除（工作目錄本身）走 `answer_always_ask`（使用者互動詢問；`-p` 無 `--permission-prompt-tool` 時拒絕），一般刪除與 `UnknownRemoval` 仍由 `auto` 經 `answer_prompt` 核准，且 `run_permission_hook`/`approve_rewritten` 與 hook 共用同一判定，`UnknownRemoval` 行為不變。新增 `tests/it/d387_auto_prompts.rs` 實際執行 `rm -rf`，`Case::new` 已斷言刪除目標與 `HOME` 皆在測試暫存目錄內，並涵蓋 auto 旗標、`permissions.prompts: auto` 設定、核准工具 allow/deny、互動模式 y/n、PreToolUse/PermissionRequest ask 與 rewritten 參數皆不由 auto 核准；`main.rs` 已註冊 `mod d387_auto_prompts`，`d183_approver.py` 僅新增 `APPROVER_BEHAVIOR`（預設 allow，既有行為不變）。`docs/usage.md` 與新增 `docs/notes/swe/D-387.md` 與行為一致。CI 唯一失敗 `active_registry::tests::concurrent_enroll_and_exit_cleanup_share_root_without_stale_files` 與 main 程式碼完全相同、與本任務無關，且已以 `quick_test.py` QUICK PASS（run 53111982704），依規則不作 FAIL 理由。

**備註：**
- `docs/usage.md:4876` 的 private-key 憑證疑慮為預存內容，本 diff 未觸及該行（本次只改第 114 行附近），非本任務缺陷，無須本任務修正。
