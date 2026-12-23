**Task ID:** PR-736-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-225 的 PR #736（swe 分支 `D-225-swe-20262343`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7a1af2533a8492ad7f922c02803fc5176219d034
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-225 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-225-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-03.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-04.diff | 4476／246 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7a1af2533a8492ad7f922c02803fc5176219d034`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-736-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 7a1af2533a8492ad7f922c02803fc5176219d034
**Review：** FAIL
- D-225｜實作缺陷｜雙引號內 `${名稱:-…}` 的單引號，解析器當成一般文字，bash（非 POSIX 模式）則會成對讀取，兩邊對字詞結尾的判斷不同，deny、ask 會漏擋，危險刪除與受保護路徑也看不到。例：deny `Bash(touch *)`、bypassPermissions 下的 `echo "${HOME:-'"'}"; touch PWN; echo "'"'}" # '`。bash 的讀法：`'"'` 成對，`}"` 結束第一個字詞，接著執行 `touch PWN`。解析器的讀法：`bash_script/word.rs` 的 `double_quoted` 以 `bare=false` 呼叫 `dollar`，`enclosed('}', false, …)` 略過單引號，把其中的 `"` 當成新的雙引號開頭，一路讀到後面的 `}"`，得到單一個 `echo` 命令，其餘是註解。解析回傳 `Ok`，`unclear` 為 false；`computes` 不成立，也沒有執行點，所以 `search_later` 不會掃描，結果是 Unmatched。把 `touch PWN` 換成 `rm -rf /` 時，`protected::later::visit` 走同一個解析結果，也不會命中。不符 FR-320-08（判定的語法須與實際執行的 shell 相同）。main 的 `braced` 已有相同讀法，但 dash 不把這裡的單引號成對讀取；本 PR 改由 bash 執行後才會在 dash 系統上執行到 `touch`。差異測試只有未加引號的 `${X:-'}'}` 與雙引號版 `"${X:-"}"}"`，沒有「雙引號內加單引號」這一格。建議：先用 bash 5.3 執行上例，確認檔案會建立；修正時 bash 讀法改為單引號成對，退回 `sh` 時兩種讀法都算；here-doc 內文中的 `${…}` 一併實測；差異測試的產生規則加入 `"${X:-'…'}"`，內容含 `"`、`}` 與不成對的單引號。

驗證範圍：本次只讀程式碼，沒有執行任何命令。解析器的行為是逐行追蹤 `word.rs`、`restrict.rs`、`later.rs` 得出；bash 的行為依其文法判斷，未實測。若實測上例沒有建立檔案，此項不成立，請附輸出後重送。

其餘核對結果：shell 選用順序、環境清理、專案層變數、沙箱內唯讀加入 bash、技能腳本依 shebang、hook／statusLine／外掛安裝維持 `sh`、工具說明、`ommd doctor` 與 REQ-320 FR-320-01～07、10 相符。前三輪退回的寫法已有修正與測試。沒有發現與任務無關的改動、暫存檔或憑證；docs/usage.md 與 docs/notes/swe/D-225.md 屬於本任務。AC-320-11 前半（`sh -c` 內層）與 AC-320-07 尚未實作的位置，PR 已註明由其他任務處理。

不擋合入的觀察（同樣未實測），可一併處理或另立任務：（1）`later.rs` 的 `remember` 只收有引號或含空白的文字，`bash <<< reboot` 這種沒有引號的單一字詞不會當成命令比對。（2）`x='rm -rf /'; trap "$x" EXIT` 只設定 `unclear`，沒有設定 `executes`，危險刪除的判定看不到；同樣內容改用 `eval "$x"` 則擋得到。
