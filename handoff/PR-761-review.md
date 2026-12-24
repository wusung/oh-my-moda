**Task ID:** PR-761-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-172 的 PR #761（swe 分支 `D-172-swe-20262374`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f92f97b7663c2bb937359fb0c780d0541dcd47fd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-172 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-172-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-02.diff | 3300／32 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f92f97b7663c2bb937359fb0c780d0541dcd47fd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-761-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f92f97b7663c2bb937359fb0c780d0541dcd47fd
**Review：** FAIL
- D-172｜實作缺陷｜`printf` 的 `%n` 會改寫 shell 變數，但仍判為唯讀（違反 FR-304-06）。`readonly/special.rs` 的 `printf()` 只擋開頭為 `-` 的第一個引數，沒有檢查格式字串。bash 內建 `printf` 的 `%n` 會把已輸出的字元數存入引數指定的變數，所以 `sh` 是 bash 時，`printf 'abc%n' PATH && ls` 會把 PATH 設成 `3`，接著執行工作目錄內的 `3/ls`。兩段都判為唯讀，不需要任何 allow 規則就免詢問執行，條件比上一輪的 `printf -v` 更寬。同一寫法也能改 `HOME`，使 `~/…` 的路徑檢查與實際讀取的檔案不同。`permission_rules/bash/allow.rs` 的 `is_harmless` 也只擋 `-` 開頭，之後的唯讀段落同樣受影響。建議：格式字串含 `%n`（含旗標、寬度、精度與長度修飾）時不算唯讀，最好只接受列出的轉換字元；兩處共用同一判定，並把 `%n` 加入固定測試、端到端測試與隨機測試片段。
- D-172｜實作缺陷｜有無法解析的 `Read(…)` deny 或 ask 規則時，萬用字元讀取仍免詢問（違反 FR-304-19「規則無法解析時視為無法確定」，該條同時適用遞迴與萬用字元）。`unclear_rules` 只在 `readonly/files.rs` 的 `tree()` 檢查；`readonly.rs` 的 `check_wild` 對會讀取內容的命令只呼叫 `content()`，沒有看這個旗標，而 `Restrictions` 又會略過 `Form::Inert` 的規則。例如 deny 為 `Read(!x)` 或漏了右括號的 `Read(secret.txt` 時，`grep -r L1 .` 會詢問，`cat *.txt`、`head *` 卻直接執行。`tests/rules.rs` 對 `Read(!x)` 只測了 `grep -r`、`rg`、`diff`。建議：`row.reads` 的命令帶未加引號的萬用字元且 `unclear_rules` 為真時不算唯讀，並補 `cat *.txt`、`head *`、`grep L1 *` 的測試。

查證方式：本次只能讀檔，沒有執行任何命令。第一點的判定路徑由讀碼確認，`%n` 的行為依對 bash 內建 `printf` 的了解，未在本機實測；修正前可在暫存目錄放假的 `3/ls`，以 `bash --posix -c "printf 'abc%n' PATH && ls"` 確認。第二點由讀碼確認。

上一輪的三點已核對：PATH 含工作目錄內的目錄、改變 shell 狀態的命令改用外部程式白名單、未加引號的萬用字元限於檔案引數，都已依修正輪 1 處理；`follow_links` 已改用 `resolve::walk`。沒有發現無關改動、scripts／hooks 改動、備份檔或憑證；既有測試的調整只換成仍會詢問的命令，斷言沒有放寬。
