**Task ID:** PR-1165-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-405 的 PR #1165（swe 分支 `D-405-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1f8898729b85685d505a2e1863bd09a127ac249b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-405 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-405-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/PR.diff | 397／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1f8898729b85685d505a2e1863bd09a127ac249b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1165-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1f8898729b85685d505a2e1863bd09a127ac249b
**Review：** PASS

已讀完 PR.diff 全部 10 個檔案（+397／−3）、checks.md、files.txt、D-405-merge-platform.md，並對照 REQ-004-hooks.md「hook 的 `if`（D-405）」章節。本 PR 僅實作 D-405 第一步（帶 `if` 的 hook 不能核准；`if` 條件比較仍屬尚未支援），與五項驗收條件逐一對照：

1. `PreToolUse` 的 `allow`/`approve` 視為沒有決定：`hook/decision.rs` 新增 `withhold_approval()`（Allow→Unset），`hook.rs` 在 `judge` 之後對所有匹配的 hook（含 HTTP hook）執行；`hook/permission_request.rs` 條件付 `Allow` 回 `HookVerdict::default()`，核准與 `updated_input` 都不採用。✓
2. `updatedInput` 仍會改寫並照一般權限流程重判：`hook/merge.rs` 僅在 decision 為 `Deny` 時才捨棄 `updated_input`，`Unset` 時保留並傳入 `PreToolUseOutcome`；由 `a_rewritten_command_is_judged_by_the_normal_rules` 測試覆蓋。✓
3. 拒絕、詢問、結束碼 2 照舊生效：`withhold_approval` 不動 `Deny`；exit 2 仍一律擋下。✓
4. 每個檔案、每個事件警告一次，不含條件與命令內容：`settings/hook_command.rs` `condition_warnings()` 逐層檔、逐事件產出一條，經 `shown_path` 附檔路徑，內文不帶條件與命令；外掛走 `plugin/hooks/load.rs` `effect_of("if")`。✓
5. 適用設定檔、外掛、代理定義與 HTTP hook：`d405_hook_if.rs` 十測試分別覆蓋 settings／plugin／agent／HTTP，GitHub quick-test `oh-my-moda-cli d405_hook_if` QUICK PASS（10 passed），CI 已顯示 PASS，不得以測試失敗為 FAIL 理由。

checks.md 複核：無巢狀重複目錄、無備份／暫存檔、無衝突標記、無碰到 scripts／hooks／.claude／.github／AGENTS.md 的策略面改動（`plugin/hooks/load.rs` 為外掛載入器原始碼，屬功能範圍）；`docs/usage.md:4876` 僅為 `CLAUDE_CODE_CLIENT_KEY` 說明欄位，非實際憑證。與任務無關的改動無；`docs/notes/swe/D-405.md` 為任務筆記，屬正常範圍。

**備註：**
- `hook/permission_request.rs` 中，條件付 `Allow` 搭 `onFailure: "block"` 且結束碼非 0/2 時，仍先進入 `failure_verdict_block`（擋下），再談「視為沒有回答」；這與「拒絕、結束碼 2 等照舊生效」一致，不列為缺陷。
- 代理定義的 `if` 不會經 `condition_warnings` 產生每檔案每事件警告，「不能核准」行為已由代理測試覆蓋；代理層啟動警告屬後續擴充，不阻塞本 PR。

判定：PASS，可合入 main。
