**Task ID:** PR-761-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-172 的 PR #761（swe 分支 `D-172-swe-20262374`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4ad37cb8f3b2c355146e8e0b13fe37de664e3c70
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-172 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-172-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-02.diff | 2760／31 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4ad37cb8f3b2c355146e8e0b13fe37de664e3c70`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-761-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4ad37cb8f3b2c355146e8e0b13fe37de664e3c70
**Review：** FAIL

- D-172｜實作缺陷｜與 allow 規則混用時，唯讀段落可能不經詢問就執行工作目錄內的程式（違反 FR-304-06）；另有萬用字元落在選項值時漏查目錄的問題（違反 FR-304-11、FR-304-19）。細節見下方 1～3。

以下由讀碼推導，沒有執行（本 tab 只讀）。

**1. 前段寫入 PATH 目錄後，後段仍以寫入前的狀態判定（必修）**
位置：`permission/readonly/locate.rs` 的 `outside`，由 `permission_rules/bash/allow.rs` 的 `is_read_only` 呼叫。`Place.changed` 只在 `files.rs` 的 `Scope::path` 使用，`outside` 沒有檢查。
情境：PATH 為 `<工作目錄>/.venv/bin:/usr/bin`，allow 為 `Bash(cp *)`，命令為 `cp evil .venv/bin/ls && ls`（`evil` 可執行）。判定時 `.venv/bin/ls` 還不存在，所以略過該目錄、找到 `/usr/bin/ls` 而放行；執行時跑的是專案的 `ls`。修正前 `ls` 段沒有規則，整個命令會詢問，因此是本 PR 新增的放行。
建議：`changed` 為真時，在找到執行檔之前，PATH 只要有位於工作目錄內的目錄（含解析連結後）就不算唯讀；`sh`、`timeout` 同樣適用。補上這個情境的測試。

**2. `SHELL_STATE` 漏列會改變變數的 `printf -v`（必修）**
位置：`permission_rules/bash/allow.rs` 的 `SHELL_STATE`。
情境：allow 為 `Bash(printf *)`，`sh` 是 bash，命令為 `printf -v PATH . && ls`。`printf` 段由規則放行，`simple` 仍為真，`ls` 段以原本的 PATH 判定為唯讀；執行時 PATH 已是 `.`，會執行 `./ls`。同檔的 `is_harmless` 已排除 `printf -v`，規則放行的路徑沒有。建議一併檢查 `let`、`wait -p` 等其他能設定變數的內建命令；改用「確定不影響 shell 狀態」的白名單較不易遺漏。

**3. 未加引號的萬用字元當成選項值或樣式時，展開後多出的引數沒有做目錄檢查（必修）**
位置：`permission/readonly/special.rs` 的 `diff`、`permission/readonly.rs` 的 `search`。`check_wild` 只檢查展開出的項目本身，不檢查目錄之下的檔案。
情境 a：`sub/` 內有目錄 `p`、`q`，命令為 `diff -r -x sub/* a`。shell 展開成 `-x sub/p sub/q a`，但 `parse` 把 `sub/*` 整個當成 `-x` 的值，`followed_tree` 只檢查 `a`。`sub/q` 中指向工作目錄外的連結，或被 deny `Read` 的檔案，會被直接讀出。
情境 b：`cd a && grep -r ../b/*`。第一個展開結果是樣式，其餘是搜尋目標，但 `files` 為空，只檢查 `.`（即 `a`）。deny `Read(//<工作目錄>/b/k/secret.txt)` 時仍可能讀出該檔。
建議：`diff`、`grep` 的選項值或樣式含未加引號的萬用字元時不算唯讀，並補測試。

**其他核對結果**：命令與選項清單、語法限制、deny → ask → hook ask → 唯讀放行的順序、`auto` 不送分類器、設定檔損毀時的處理，都符合 REQ-304 A 階段。六個既有測試檔只換成仍會詢問的命令，斷言沒有放寬。沒有無關改動、scripts／hooks 改動或憑證。

**CI**：/home/ubuntu/Workspace/oh-my-moda/handoff/D-172-verify-fail.md 記錄同一個 head 的 CI build 失敗（run 51498645440）。原因不在該單中，本次未查，也不是上述判定的依據；重推前需一併處理。
