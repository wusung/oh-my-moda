**Task ID:** PR-1210-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-446 的 PR #1210（swe 分支 `D-446-swe-20262905`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2e5121fe0ca4b3f0bca54f29853633f0417e5800
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1210/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-446 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-446-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1210/PR.diff | 286／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1210/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1210/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2e5121fe0ca4b3f0bca54f29853633f0417e5800`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1210-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2e5121fe0ca4b3f0bca54f29853633f0417e5800
**Review：** PASS

任務 D-446（--dangerously-skip-permissions 生效，PR #1210），7 個檔案 286 加／3 刪。判定摘要如下：

驗收與 REQ 對應：REQ-293 AC-293-01 旗標以 clap 引數接受，不會回報 unexpected argument；未動到資料夾信任對話框邏輯（d114_dialog.rs 未變更），對話框照常顯示，不被旗標略過，符合。D-446 設計：`--dangerously-skip-permissions` 等同 `--permission-mode bypassPermissions`，走同一 `apply_gate` 路徑；`disableBypassPermissionsMode` 開啟時降回 Manual 並印 `permission-mode-gate ... requested=BypassPermissions fallback=Manual`；`deny` 規則不受旗標影響，與現行 bypassPermissions 行為一致，符合。

正確性：`args.rs` 移除 `#[allow(dead_code)]`，補說明，旗標現被 `setup::effective_permission_mode(args)` 讀取，不再是死碼。`setup.rs` 新增 `effective_permission_mode`；帶旗標回傳 `Some(BypassPermissions)`，同時給 `--permission-mode` 非 bypassPermissions 值時以旗標為準並於 stderr 印一行說明（Lead 裁決 D-446-2）；未帶旗標時原封不動回傳 `args.permission_mode`，與主線行為完全相同。呼叫點方面，`load_cli_settings`（被 app.rs 與 commands/default.rs 呼叫）及 `interactive.rs` 互動迴路皆已改用 `effective_permission_mode`，所有 CLI 入口經同一閘門，無旗標不生效的殘留路徑。

測試：新增 `tests/it/d446_skip_permissions.rs` 5 項測試（旗標放行寫入／無旗標預設拒絕／閘門擋下並印警告／旗標覆寫 --permission-mode／deny 規則仍生效），已於 `tests/it/main.rs` 依字母序註冊（d444 → d446 → doctor）。單一函式與檔案長度皆在 module_lint 上限（setup.rs 540→約 558 行、args.rs 498→500 行、新測試 233 行，皆 ≤ 800；tests/it 下非 src 內嵌測試區塊，不受 30 行限制）。

其他：未觸碰 scripts／hooks／.claude／.github／AGENTS.md；無資源類／策略面路徑，不需使用者在 GitHub 合併；無憑證、無巢狀重複目錄、無備份／暫存檔、無合併衝突標記；docs/usage.md 僅補充該旗標說明段與 REQ-293 參照。

**備註：**
- docs/usage.md:4884 的「private-key」疑似憑證係預先存在，本 diff 未觸及（本 PR 僅動到約 592 行的說明段），不歸責於本 PR，建議由 lead 排程另行清理。
- `d446_flag_overrides_permission_mode` 併給 `--permission-mode plan` 時，stderr 會印「旗標覆蓋說明」與閘門降級警告兩行，屬設計取捨（D-446-2 旗標為準），非缺陷。
- 本審查為唯讀，未編譯或執行測試；測試通過與否以 CI `quick_test oh-my-moda-cli d446_`（預期 5 項 QUICK PASS）為準，CI 的 build／test／lint 與 merge-guard 由腳本另行判定；若 CI 回報測試失敗，須退回 D-446 分支修正後重推。
