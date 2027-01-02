**Task ID:** PR-1217-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-444 的 PR #1217（swe 分支 `SA-444-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6b88f3f2fa44891634b2c4d24cd029262d720ce0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-444 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-444-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-03.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-04.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-05.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-06.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-07.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-08.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-09.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-10.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-11.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-12.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-13.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-14.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-15.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-16.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-17.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/PR.part-18.diff | 1631／23197 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1217/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6b88f3f2fa44891634b2c4d24cd029262d720ce0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1217-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6b88f3f2fa44891634b2c4d24cd029262d720ce0
**Review：** FAIL
- SA-444｜實作缺陷｜oh-my-moda/crates/oh-my-moda-hooks/src/hook.rs:265-267：移除 D-405 安全行為 `withhold_approval()`，帶 `condition` 的 PreToolUse hook 現在能核准工具呼叫（原擋下），與 SA-444 無關，安全退化。
- SA-444｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs:80-142、187-191：回復 D-391（PR #1196），前景預設逾時 120s→30s、忽略 per-call `timeout` 引數、移除 `BASH_DEFAULT_TIMEOUT_MS`/`BASH_MAX_TIMEOUT_MS`，與 SA-444 無關，現有行為退化。
**備註：**
- PR 宣稱 scope 僅三檔（plugin_hint.rs、plugin_hint/tests.rs、sa444_subprocess_marker.rs），實際異動 bash.rs、hook.rs、subprocess.rs、statusline/exec.rs、hook/spawn.rs、mcp/connection.rs、lib.rs、tests/it/*.rs；除上述兩項退化外，餘為 SA-444 子行程標記（CLAUDECODE=1/CLAUDE_CODE_CHILD_SESSION=1）與 `<claude-code-hint />` 移除所需配線，AC-412-01/02/04 可予達成。
- docs/qa、docs/test-reports、docs/acceptance、docs/architecture、docs/bootstrap、scripts/*.py 大量刪除，未在合併單說明中提及；ci.yml 刪除 callsite_lint 步驟、quick-test.yml 刪除 sandbox tools 設置，屬與任務無關的 CI/文件變更，未列為 FAIL（是否違反 CI 必要規範待 PM 判定）。
