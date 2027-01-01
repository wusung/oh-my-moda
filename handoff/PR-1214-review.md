**Task ID:** PR-1214-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-397 的 PR #1214（swe 分支 `D-397-swe-20262906`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** aea0ec1ff38df4aacd29710dae3c84bb77f6aff0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-397 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-397-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/PR.diff | 349／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `aea0ec1ff38df4aacd29710dae3c84bb77f6aff0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1214-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** aea0ec1ff38df4aacd29710dae3c84bb77f6aff0
**Review：** PASS
**備註：**
- Head 與 D-397 合併單及 PR.diff 記載一致（aea0ec1ff38df4aacd29710dae3c84bb77f6aff0，40 位）。
- 15 個檔案、349 新增／25 刪除，皆與 D-397 目的相關：背景紀錄欄位與寫回（store.rs、trust.rs）、plan_mode 變更回呼（plan_mode.rs）、attach/respawn 流程（attach.rs、commands/background/mod.rs）、互動循環啟動寫回與讀取套用（interactive.rs、setup.rs）、紀錄模式優先於旗標與 defaultMode（auto_mode_notice.rs）、單元測試（auto_mode_notice/tests.rs）、整合測試與 main.rs 註冊（d397_attach_mode.rs、tests/it/main.rs）、使用說明（usage.md）、SWE 筆記（docs/notes/swe/D-397.md）、模組行數基準（scripts/module-baseline.json 197→195，與 interactive.rs 淨刪除 2 列相符）。
- 驗收條件對照 REQ-036 D-397 章節：FR-036-26（attach/respawn 沿用工作階段目前權限模式；attach 旗標與 defaultMode 不覆蓋；bypass 仍受 REQ-411 檢查，apply_permission_mode 閘門未繞過）、AC-036-29（--bg --permission-mode plan 後 attach 仍為 plan）、AC-036-30（附加中切 manual 再 attach 為 manual）。d397_ 6/6、d181_terminal_text 10/10、d248_background_worktree 20/20 於平台文件記為 QUICK PASS；PR.diff 無 d397_debug／D397-DEBUG／debug_log；module_lint 基準已下修並與程式碼同一 commit。
- 正確性複查：`mode_to_string` 將 Manual 寫為 "manual"，其餘以 camelCase 序列化（"plan"）；`from_str_value` 不分大小寫讀取，故 "plan"/"manual"/"zzz" 與回退 manual 皆可正確循環；`Absent`（無紀錄／無旗標）不覆寫 settings defaultMode，避免重現 d248 bypassPermissions 被拒；`Unrecognised` 回退 Manual，不會採用較寬模式。
- 未列為 FAIL：docs/usage.md:4877 的 "private-key" 命中為 mTLS 憑證環境變數說明文件，非本次改動範圍，也非實際憑證；interactive.rs 將 init_scratchpad 與 plan_mode 寫回合併為同一語句（rustfmt 風格 nit，不影響編譯與行為）；移除 D-018 TTY 註解（純文件）；follow_log 新增 10 秒上限為設計取捨（避免 attach 對長期存活背景行程卡死）；d114_support/mod.rs 新增未用變數 `abs`，本專案預設允許警告，屬小瑕疵。
