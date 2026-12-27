**Task ID:** PR-896-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-304 的 PR #896（swe 分支 `D-304-swe-20262524`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 629fbffe077627cd0eb2989080ac3c63501ff235
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-896/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-304 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-304-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-896/PR.diff | 80／37 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-896/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-896/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `629fbffe077627cd0eb2989080ac3c63501ff235`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-896-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 629fbffe077627cd0eb2989080ac3c63501ff235
**Review：** PASS

**審查摘要：** D-304（PR #896）4 個改動檔全部讀完，與合併單驗收條件一致：
- `scripts/py/sandbox_gc.py`：新增 `SANDBOX_KEEP_MAX`（預設 3）份數上限與 `SANDBOX_CAP_IDLE_H`（預設 2 小時）；超過上限的 `YYYYMMDD-HHMMSS` 沙盒依名稱新到舊，第 3 個以後改用短閒置門檻，使用中者（pane／行程 cwd、proc_guard）仍不刪；新增 `--stamps-only`（boot-sandbox.sh 建立前呼叫，只處理時間戳名稱）與 `relevant()`（排除 regress-pin 固定執行檔，不再阻塞全部沙盒刪除）。
- `scripts/py/proc_guard.py`：`Unknown` 新增 `argv0` 欄位（有預設值，不影響其他呼叫），`probe` 填入 cmdline 第一欄，供 `sandbox_gc.py` 識別 regress-pin。
- `scripts/boot-sandbox.sh`：`clean()` 改為呼叫 `sandbox_gc.py --stamps-only --apply`，移除舊 `KEEP_H`/`TGT_H`/`KEEP_N` bash 邏輯；GC 失敗不影響建立。
- `scripts/tests/test_sandbox_gc.py`：新增 cap 測試與 regress-pin 測試，期望值與上述實作已逐條核對一致。
未發現可重現的正確性缺陷、合併衝突標記、備份／暫存檔、`crates/` 外 `.rs`、憑證或與任務無關的改動；未觸碰 `scripts/py/pr_policy.py`（資源／策略路徑無變更），PASS 後由 platform 以腳本 `merge commit` 合併。

**備註：**
- `boot-sandbox.sh --clean` 現在會把 `sandbox_gc` 的結束代碼（PARTIAL 時 `exit 1`）直接往外拋，舊版 `clean()` 一律 `exit 0` 並印「清理失敗（不影響建立）」；--clean 的呼叫者需留意此行為差異。
- 「其餘自動刪除」實為「超過 3 份的時間戳記沙盒，閒置 ≥ `SANDBOX_CAP_IDLE_H`（預設 2 小時）才刪除」，非立即刪除，與 `sandbox_gc.py` 檔頭說明一致，非缺陷。
