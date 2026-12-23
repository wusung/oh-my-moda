**Task ID:** PR-736-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-225 的 PR #736（swe 分支 `D-225-swe-20262343`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 39c3f0472ec912ed8ef73c7bbc990e11ac2226f4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-225 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-225-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-02.diff | 2647／198 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `39c3f0472ec912ed8ef73c7bbc990e11ac2226f4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-736-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 39c3f0472ec912ed8ef73c7bbc990e11ac2226f4
**Review：** FAIL

- D-225｜實作缺陷｜陣列元素指定的索引在單引號內含 `$(…)` 時，deny、ask 會漏擋，例如 deny `Bash(touch *)`、bypassPermissions 下的 `a['b[$(touch PWN)]']=1` 與 `a['$(touch PWN)']=1`。bash 會計算索引並執行其中的命令（與本 PR 已擋的 `${a['$(touch PWN)']}`、`declare 'a[$(touch PWN)]=1'` 同一機制）；改用 bash 前 dash 只把它當成找不到的命令，所以這是本 PR 在 dash 系統上新出現的繞過，不符 FR-320-08（判定須與實際執行的 shell 相同）與 FR-153-29。原因：`bash_script/word.rs` 的 `word_parts` 把單引號內容當成純文字，不產生 `subs`；`permission_rules/bash/restrict.rs` 的 `Texts::words` 只對 `evaluated::operands` 的結果再解析，而 `operands` 只列測試式與 `let`、`declare` 等內建命令，沒有變數指定的索引，`unclear` 也不會成立。

依據與限制：以上由閱讀原始碼得出，review 沒有執行權限，未實跑；修正前請先以真正的 bash 與 `judge` 重現。

修正要求：指定的索引（含 `+=`、命令前的指定 `a['…']=1 cmd`、只有指定而沒有命令）交給 `Texts::evaluated` 比對。複合指定 `a=(['b[$(touch PWN)]']=1)` 會被拆成 `Group` 內的字詞，`assignment` 不認得沒有名稱的 `['…']=1`，須一併檢查。三種寫法加進 `d225_bash_permissions.rs` 的 `TOUCHING`；`differential.rs` 的 `Writer` 目前只在 `let`、`declare` 等後面產生 `quoted_index`，沒有產生直接指定，因此 11,800 個命令都碰不到，請補上這類產生規則。

其餘核對：allow 端沒有同樣問題（只有指定時不放行，非安全變數的前綴也不去除）。選用順序、環境清理、沙箱內同一個 bash、`${ …; }`／`${| …; }`、`[[ … ]]` 文法、退回 `sh` 的兩種解讀、hook／`statusLine`／外掛安裝維持 `sh`，讀碼未發現其他缺陷。`d219_bash_rules.rs` 移出 deny 清單的兩個命令理由成立，並有測試確認檔案沒有建立。AC-320-11 前半由 D-220 補測、AC-320-07 未實作的位置由各任務補測，與交接單範圍一致。crates/ 外的兩個檔案（`docs/notes/swe/D-225.md`、`docs/usage.md`）與任務相關。

次要（不影響判定）：`loop_/rule_decision.rs` 的 `judge(...)` 呼叫中 `&permissions.allow,&permissions.ask` 逗號後缺空白。
