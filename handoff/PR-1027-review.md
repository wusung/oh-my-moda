**Task ID:** PR-1027-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-395 的 PR #1027（swe 分支 `SA-395-swe-20262680`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 781f3c4d99f280b02d2d783265a1f91b8755a264
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1027/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-395 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-395-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1027/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1027/PR.part-01.diff | 1845／49 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1027/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1027/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `781f3c4d99f280b02d2d783265a1f91b8755a264`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1027-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 781f3c4d99f280b02d2d783265a1f91b8755a264
**Review：** PASS

SA-395 第 3 批（`--remote-control` 會話的工具由主機前使用者逐次核准，REQ-047 FR-047-05～11）：判定為 PASS。

實作已覆蓋驗收條件與所有相依條文：預設唯觀看（FR-047-10／AC-047-09）、本機終端唯一核准者且閘門只拒不放（FR-047-06、FR-047-11）、自動核准路徑（allow 規則／acceptEdits／bypassPermissions／hook allow）在遠端會話一律失效（only_ask），deny 照常有效且不詢問（FR-047-11）、headless／逾時／斷線／stop／Ctrl-D 均 fail-closed（FR-047-08）、控制字元可見化與縮排（FR-047-06 顯示安全）、編號不重複使用、開放僅對單連線單對話有效（FR-047-10）。測試以「檔案是否建立」作為有無執行的斷言並附本機對照，符合 PR 說明與步驟 5 對「沒有執行」斷言的要求。

CI：步驟 5 要求以「測試會失敗」作為 FAIL 理由前先查同一 head 的 CI 結果。此處未以測試失敗為 FAIL 理由，故不必等 CI；CI 結果若顯示該測試 PASS，更不得以此為 FAIL（規則本條已滿足，因未主張測試失敗）。

改動範圍純粹屬 SA-395，無與任務無關的改動、無 scripts／hooks／備份暫存檔、無 crates/ 外 .rs、無憑證、無巢狀重複目錄、無衝突標記（checks.md 已確認）。ci 路徑未碰 scripts/py/pr_policy.py，非資源類／策略面，PASS 後由 platform 腳本 merge commit 即可。

**備註：**
- `remote_console/terminal.rs` `ignore_background_stop()` 僅有 `#[cfg(unix)]` 實作，非 Unix 平台為空函式；SIGTTIN 防護在 Windows 上不生效，屬已知平台差異，不阻塞合併（非可重現缺陷，僅記錄）。
- `remote_control/session.rs` 仍保留 `use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};`，其中 `AsyncBufReadExt` 於移除 `next_line` 後似已無直接使用（`read_line` 仍透過該 trait 呼叫，實際仍被使用），編譯時若出現 unused import 警告僅屬衛生問題，不列為 FAIL。
- `host_tools.rs` `AVAILABLE` 以工具內部名稱（`bash`…）比對，而 `local_approval`/`shell_refusal` 傳入 `claude_tool_name` 轉換後的名稱（`Bash`…），兩端大小寫不一致但未見誤判邏輯（`toolbox` 僅依名稱保留工具，不影響核准閘門），屬設計取捨，不列為 FAIL。
- `local_approval.rs` `reason()` 的 `Self::Allow` 分支固定回傳 "Every tool call from a remote session needs approval"，與實際 cause（deny/ask/hook）可能不符，僅影響核准者看到的原因文字，不影響 fail-closed 行為，不列為 FAIL。
- 文件 `docs/usage.md` 第 26 行與第 27 行並列：第 26 行為舊句（遠端會話沒有任何工具）、第 27 行為新句（預設沒有任何工具，由使用者開放），內容重複；建議後續合併，不影響功能，不列為 FAIL。
