**Task ID:** PR-761-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-172 的 PR #761（swe 分支 `D-172-swe-20262374`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7a505cedc0945fa8c049857a02f65d16a7611624
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-172 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-172-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-03.diff | 3857／65 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7a505cedc0945fa8c049857a02f65d16a7611624`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-761-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7a505cedc0945fa8c049857a02f65d16a7611624
**Review：** FAIL

- D-172｜實作缺陷｜`ps -auxe`、`ps -axe`、`ps -ax -e` 會被判為唯讀，不詢問就列出同一使用者其他行程的環境變數，可能包含 ommd 本身的 API 金鑰。`readonly/special.rs` 的 `ps()` 只在「有不以 `-` 開頭的引數」時（`bsd`）才檢查小寫 `e`，這三種寫法的引數全部以 `-` 開頭，所以放行。但 procps 先以 SysV 語法解析，`-x` 不被接受、或 `-u` 後面的使用者 `xe` 不存在時，會改用 BSD 語法重新解析同一組引數（man ps 對 `ps -aux` 的說明），此時 `e` 是「顯示環境變數」。`BashTool` 以 `remove_inherited_credentials` 移除子行程的金鑰，這個寫法可從 ommd 行程的環境讀回來，且 `-p`、`plan`、`dontAsk` 都直接執行。修正：引數可能退回 BSD 解讀時（以 `-` 開頭的短選項群組同時含 `x` 與 `e`、`-u` 的值含 `e`，或分散在不同引數），一律不算唯讀；較簡單的做法是只接受列出的寫法，例如 `-e`、`-f`、`-ef`、`aux`。測試補上這三種寫法與 `ps -auxwwe`、`ps -ax -ef`，`ps aux`、`ps -ef` 照常放行，並以真正的 `ps` 核對輸出不含預先放入的環境變數標記。

依據與限制：本項由讀碼與 procps 的行為推得，審查權限只讀，沒有實際執行。本機為 procps 4.0.4，`/usr/bin/ps` 內含「must set personality to get -x option」錯誤字串，與上述退回路徑相符。請先以假的環境變數重現，再修正。REQ-304 命令清單的 `ps` 條件（只有存在不帶 `-` 的引數時才限制 `e`）有同樣的缺口，建議 SA 一併修訂；實作先從嚴不違反 REQ，結果只是多詢問一次。

其餘核對：前幾輪退回的項目（PATH 改寫、看不懂的 `Read` 規則、隱形字元、`strings -o`、`rg` 的標準輸入重新導向）在這個 head 都已修正並有測試。規則、hook、fail-closed 的優先順序，路徑與萬用字元檢查，以及與 allow 規則混用時的限制，讀碼沒有發現其他缺陷。沒有無關改動、備份檔、巢狀目錄或憑證；沒有改到 scripts 與 hooks。

次要（不影響判定）：`permission_rules/bash/tests/readonly.rs` 開頭的註解引用 `tests/d172_rules_fuzz.rs`，該檔不存在，實際是 `tests/d172_readonly_fuzz.rs`；`protected/tests.rs` 的 `alone()` 在 `->` 之後少一個空格。
