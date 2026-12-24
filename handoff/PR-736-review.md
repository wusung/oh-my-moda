**Task ID:** PR-736-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-225 的 PR #736（swe 分支 `D-225-swe-20262343`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9d73fcab7d09b4341fbf42b92bc872676011e982
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-225 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-225-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-03.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-04.diff | 5247／258 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9d73fcab7d09b4341fbf42b92bc872676011e982`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-736-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9d73fcab7d09b4341fbf42b92bc872676011e982
**Review：** FAIL
- D-225｜實作缺陷｜有兩種寫法，bash 會執行後面的命令，解析器卻把它當成註解或 here-doc 內文並回傳 `Ok`，deny、ask、受保護路徑與危險刪除都看不到，不符 FR-320-08（判定的語法必須與實際執行的 shell 相同）。以下 `⏎` 為換行，情境為 deny `Bash(touch *)`、bypassPermissions。（一）extglob 樣式中的 `#`：`shopt -s extglob⏎echo @( #); touch PWN⏎)`。bash 逐行解析，第二行把 `@( #)` 讀成一個字詞，接著執行 `touch PWN`，到第三行才是語法錯誤。解析器的 `word_parts` 在 `(` 結束字詞，`script()` 把括號當成子 shell，`#` 之後到行尾當成註解，再以第三行的 `)` 正常結束。（二）未加引號的 here-doc 以反斜線換行拆開分隔字：`cat <<EOF⏎EO\⏎F⏎# \⏎touch PWN⏎EOF`。bash 先接續成 `EOF` 並結束 here-doc，註解行尾的反斜線不接續，所以執行 `touch PWN`。原文的讀法把它當成 here-doc 內文，`segment::readings` 去掉反斜線換行後的讀法又把它當成註解。受保護路徑與危險刪除只用 `bash_script::readings`，沒有去掉反斜線換行的讀法，所以拿掉註解那一行、改成 `cat <<EOF⏎EO\⏎F⏎rm -rf /⏎EOF` 也看不到。兩例的 `unclear` 都是 false，也沒有計算點或執行點，不會進入 `first_commands` 或 `scan`，deny 的結果是 Unmatched。

### 證據與限制
以上由程式碼逐步追蹤與 bash 的解析規則推得，本 tab 不能執行命令，沒有實測。修正前請先以 bash 5.3.9 確認，只用標記檔，不要執行 `rm`。

第一種在 dash 是語法錯誤、不會執行，因此是改用 bash 後新出現的漏擋。第二種的讀法沿用 D-219，dash 是否也會執行沒有確認。

兩種都是刻意構造的寫法，一般命令很少出現。allow 方面：第一種因為含 `( … )` 不會放行；第二種因為含會展開的 here-doc 也不會放行。

### 為什麼隨機測試沒有找到
`tests/characters.rs` 的片段沒有 `shopt -s extglob`，也沒有 `@(`、`!(` 等開頭；here-doc 的分隔字只有單一字元 `E`，不可能被反斜線換行拆開。48 萬個命令漏擋 0，不涵蓋這兩類。

### 修正要求
1. 緊接在 `?`、`*`、`+`、`@`、`!` 之後的 `(`，內含 `#` 等會讓兩種讀法結果不同的內容時，回傳 `Broken`，沿用本輪「分不清楚就視為看不懂」的做法。
2. 未加引號的 here-doc 比對分隔字時，先接續行尾的反斜線；或接續後結果不同時回傳 `Broken`。受保護路徑與危險刪除要有相同的處理。
3. 兩例加入固定測試，含 deny、受保護路徑與危險刪除（只判定，不執行）。
4. `characters.rs` 加入先開啟 extglob 的執行方式與 `@(`、`!(` 片段，並加入兩個字元以上的分隔字。先在本 head 上執行，確認抓得到。

### 其他核對結果
上一輪退回的 `"${X:-'"'}"` 類寫法已改為 `Broken`，後面的命令由 `first_commands` 找出，並有三種 shell 的對照測試。

選用順序、1 秒檢查、環境清理、專案層變數、沙箱、工具說明、`doctor`，以及 hook、`statusLine`、外掛安裝維持 `sh`，都與 FR-320-01～07、10 相符。AC-320-14 的數據在 `D-225-swe-20262343.md`。AC-320-11 前半由 D-220 補測，AC-320-07 中尚未實作的位置由各自的任務補測，都已寫明，不列為缺陷。

沒有發現與任務無關的改動、備份檔、巢狀目錄、憑證或 scripts／hooks 的改動。
