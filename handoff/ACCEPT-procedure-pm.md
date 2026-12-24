**Task ID:** 由推進器 prompt 指定（「請執行 本檔，Task ID: <ID>」）
**From:** coordinator（流程，依 skill reference/lifecycle.md 原 §4.2 C；使用者 2026-12-06：「調整為 qa 做執行驗收測試。pm 做判定」）
**To:** pm
**Assignee:** pm（wD:pW）
**Background:** qa 已在沙盒用已部署的 ommd 逐條實測並 commit 驗收檔。PM 是需求擁有者，**不重測**，只核對 qa 的證據是否足以支持結論，並判定 PASS／FAIL；FAIL 時再判斷退回原因是「實作缺陷」還是「需求待釐清」（使用者 2026-12-06：「把問題由 sa/pm 釐清楚，重派 dev-N，或是很單純也可以直接重派 dev-N 處理」）。
**Scope:** 只判定 prompt 指定的那一個 Task ID；不改程式碼、不重新部署、不重測。
**Acceptance Criteria:**
1. 驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md` 末尾有「## PM 判定」，最後一行是 `ACCEPTANCE PASS` 或 `ACCEPTANCE FAIL`；FAIL 時判定段有一行 `**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`。
2. backlog 該列：PASS → `Done`；FAIL → `Redo`（Notes 加「驗收 FAIL：條件 #n（分類），見 docs/acceptance/<ID>.md」）。
**Steps:**
1. Read 驗收檔（**重驗**：檔內有 `## 重驗` 段時，只判定最後一個 `## 重驗` 段；前面各輪是歷史紀錄，舊的判定行與分類不再有效。判定段照步驟 4 追加在檔案最末尾）；Bash `rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 找出 REQ，Read 該 REQ 的驗收條件。　另 Bash `git -C /home/ubuntu/Workspace/oh-my-moda cat-file -e main:oh-my-moda/tests/acceptance/<ID>.sh && echo 有腳本`：本規則生效（2026-12-06 21:50）後的驗收段（含重驗）都必須附 qa 的驗收腳本，沒有腳本＝證據不足（不判定，請 lead 安排 qa 補）；之前的舊驗收段不要求。
2. 核對（不重測）：qa 有沒有漏測的條件、有沒有把條件放寬、每個 ✅ 的真實輸出是否真的支持該條件、⏭ 的理由是否成立。證據不足 → 不判定，`herdr agent prompt wD:pT "驗收 <ID> 證據不足：<缺什麼>，請安排 qa 補測"`，本輪結束。
   **硬規則（lead 2026-12-20：SA-258 與 SA-013/096/100/104/111/117/118 把「功能未實作」寫成「非 ommd 缺陷」判 PASS，SA-013 把 unexpected argument 判 ✅）：**
   - (a) ⏭ 只能用於環境限制（例：需 claude.ai 帳號、需實體裝置）。判 PASS 前，每個 ⏭ 條件都要 Bash `git -C /home/ubuntu/Workspace/oh-my-moda grep -n "<該 AC 的關鍵識別字>" <部署 hash> -- oh-my-moda/crates` 確認在部署版有**執行路徑上的呼叫者**（不是只有定義、註解或設定結構欄位）；找不到 → 視為未實作，判 ❌。
   - (b) 功能未實作、選項／子命令不存在（`unexpected argument`、`unrecognized subcommand`、help 沒列）一律 ❌，分類＝實作缺陷；不得寫成「非 ommd 缺陷」或 ⏭。
   - (c) 全部條件都是 ⏭ → 不得判 PASS（證據不足，依上方請 lead 安排補測或判 FAIL）。
   - (d)「需互動 TTY」不算不可觸達：須以 herdr pane 實操（先例 SA-221 AC-09）或腳本 `script -qec`；qa 未實操就 ⏭ → 證據不足。
3. 判定 FAIL 時決定分類（寫在判定段，附一句理由）：
   - **實作缺陷**：REQ 與驗收條件清楚，只是程式沒做到或做錯 → 推進器直接開 Redo 專用 dev-N 修。
   - **需求待釐清**：驗收條件與 REQ 矛盾、條件依賴其他任務（如 AC 阻塞於另一個 REQ）、REQ 已或將變更、無法判斷 dev 該做什麼 → 推進器先推你執行 `handoff/CLARIFY-procedure-pm.md`，釐清後才派 dev-N。
4. 用 Bash heredoc 在驗收檔末尾追加：
   ```
   ## PM 判定（<日期時間>）
   - 核對結果：…（漏測／放寬／證據問題，沒有就寫「qa 證據充分」）
   **判定版本：** <部署版本，例 0.11.0-rc.2 或 v0.11.0>（PASS 判定必填；推進器據此確認 PASS 對應目前部署）
   **分類：** 實作缺陷|需求待釐清 —— <理由>（PASS 時省略此行）
   ACCEPTANCE PASS|FAIL
   ```
5. Read backlog 該列 → Edit 狀態欄（old_string 從 Read 輸出逐字複製）：PASS 改 `Done`；FAIL 改 `Redo` 並在 Notes 加「驗收 FAIL：條件 #n（<分類>），見 docs/acceptance/<ID>.md」。
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "Accept <ID>: PASS|FAIL（PM 判定）" -- oh-my-moda/docs/acceptance/<ID>.md oh-my-moda/docs/requirements/backlog.md`，貼 `git log -1 --stat` 真實輸出（skill reference/handoff.md §4.1 B.7）。
7. 不必通知 lead：Redo 由推進器自動處理（實作缺陷 → 開 dev-N；需求待釐清 → 推你釐清）。
**撤回先前判定（2026-12-20 ACC-WITHDRAWN；起因：SA-110 在 89a0096ca 撤回 PASS，撤回段沒有判定行，推進器仍讀到舊 PASS、推你標 Done）：** 複核發現已寫的 PASS／FAIL 不成立、要 qa 重驗時：
   - 硬規則：**不得刪改舊的判定行與判定段**（歷史紀錄）；只在驗收檔末尾追加撤回段，最後一行逐字是 `ACCEPTANCE WITHDRAWN`：
   ```
   ## PM 撤回判定（<日期時間>）
   - 撤回理由：…（哪一條判定不成立、依據）
   ACCEPTANCE WITHDRAWN
   ```
   - backlog 該列改回 `Deployed`（Notes 加「PM 撤回判定，待 qa 重驗，見 docs/acceptance/<ID>.md」）；commit 同步驟 6（訊息 `Accept <ID>: WITHDRAWN（PM 撤回）`）。
   - 不必另寫「## 重驗（待 qa）」佔位段：推進器（`scripts/py/acc_stale.py`）把 WITHDRAWN 判為過期「PM 撤回判定」，規則 6① 排 qa 重驗、不推你標 Done／Redo；qa 追加的「## 重驗」段寫入實測結果後，才推你照步驟 1～6 判定該段。
**Notes:** 不要載入任何 skill；不 prompt 自己；不送 coordinator；所有指令用 Bash tool 實際執行。本檔是常設程序，不需回覆 Received；每次只處理 prompt 指定的 Task ID。
