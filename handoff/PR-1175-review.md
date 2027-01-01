**Task ID:** PR-1175-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-416 的 PR #1175（swe 分支 `D-416-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fc0e02b1136106b6261619fb90523eb608c1f6a6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1175/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-416 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-416-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1175/PR.diff | 282／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1175/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1175/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fc0e02b1136106b6261619fb90523eb608c1f6a6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1175-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fc0e02b1136106b6261619fb90523eb608c1f6a6
**Review：** PASS

D-416：`oh-my-moda-config/src/settings/hook_policy.rs` `apply` 另以 `evaluate(&switches, &others, false)` 求狀態列範圍（第三參數 `false` 使 `--bare` 不納入狀態列限制，符合 AC-4）；對 managed／file 兩層，`status_scope.runs(layer)` 為 false 時將 `settings.statusline` 重設為預設，實作 FR-167-14 / AC-167-15：
- managed `disableAllHooks: true` → 所有層狀態列命令均不執行（AC-1）。
- `allowManagedHooksOnly` 生效，或非 managed `disableAllHooks` 合併後為 true → 僅保留 managed 的 `statusLine`；managed 未設定則停用且不警告（AC-2）。
- 專案層 `disableAllHooks: false` 視為未設定，不能解除使用者停用；會話中重讀後限制仍在（AC-3）。

新增測試 `d416_status_line_policy.rs` 六項（d416_managed_disable_all_hooks_stops_every_status_line、d416_allow_managed_hooks_only、d416_non_managed_disable_all_hooks、d416_project_false_does_not_lift_user_disable、d416_reload_keeps_the_restriction、d416_bare_still_runs_the_user_status_line）已於 head fc0e02b QUICK PASS（6 passed / 0 failed，GitHub run 53107747281），CI 已顯示 PASS，不得以「測試會失敗」作為 FAIL 理由。`tests/it/main.rs` 已登記 `mod d416_status_line_policy`；checks.md 確認：無衝突標記、無巢狀重複目錄、無備份/暫存檔、未動 scripts／hooks／.claude／.github／AGENTS.md、`docs/usage.md` 僅補充 v0.12.0 狀態列政策說明。

備註：
- `docs/usage.md:4877` 的 private-key 樣式比對為既存內容，不在本 PR 改動行（3051、3549-3552）內，不列為問題。
- 已讀取 REQ-167（`oh-my-moda/docs/requirements/sa/REQ-167-allow-managed-hooks-only.md`），FR-167-14 與 AC-167-15 與本 PR 驗收條件一致；D-416 backlog 欄位亦登記驗收為 REQ-167 FR-167-14、AC-167-15。
