**Task ID:** PR-736-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-225 的 PR #736（swe 分支 `D-225-swe-20262343`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 489e957314c52b9fe3f587b65454b6d7785d8975
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-225 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-225-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-03.diff | 3284／214 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `489e957314c52b9fe3f587b65454b6d7785d8975`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-736-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 489e957314c52b9fe3f587b65454b6d7785d8975
**Review：** FAIL
- D-225｜實作缺陷｜本次新增的「命令開頭 `名稱[…]` 視為一個字詞」套用到不是命令開頭的位置，會把後面真正執行的命令當成索引吞掉，deny、ask 漏擋。例：deny `Bash(touch *)`、bypassPermissions 下的 `-p a[1;touch PWN;b]`、`-- a[1;touch PWN;b]`、`A=1 ! a[1;touch PWN;b]`。原因：`bash_script.rs` 的 `script()` 以 `leading = leading && (assignment(…) || LEADING.contains(…))` 判斷，不看保留字是否在有效位置；`LEADING` 又含 `-p`、`--`。bash 只在 `time` 之後把 `-p`、`--` 當選項，變數指定之後的 `!`、`if`、`{` 等也只是一般命令名稱，所以後面的 `a[1` 是普通引數，`;` 照常分隔，`touch PWN` 會執行。解析器卻得到單一命令且回傳 `Ok`：`unclear` 為 false、`computes` 也不成立（沒有 `]=`），`Bash(touch *)` 沒有可比對的段。main 沒有 `index` 模式，會在 `;` 切開並擋下，所以是本 PR 新增的漏擋，不符 FR-320-08 與 FR-153-29（任一段符合就生效）。受保護路徑與危險刪除的判定共用同一個解析器，`-p a[1;rm -rf /;b]` 同樣看不到 `rm`。建議：保留字只在前面全是有效保留字時才延續命令開頭（變數指定之後只接受變數指定），`-p`、`--` 只在 `time` 之後有效，可比照 `condition.rs` 的 `expects_command`；並把上述案例加入 `tests/reevaluated.rs`、`bash_script/tests.rs`、受保護路徑測試，差異測試的產生規則也加入「`-p`／`--`／指定＋保留字」接 `a[1;命令;b]`。

查證方式：以上由讀 diff 與分支原始碼逐步推得，bash 的行為依其文法判斷，本 tab 不能執行命令，沒有實跑；修正時請先以 bash 確認 `touch` 會執行。PR 自己的測試已有相同前提：`x a[ 1; b ]` 切成兩個命令，`time -p -p` 的第二個 `-p` 是一般命令。

其他核對結果：上一輪退回的 `a['$(touch PWN)']=1`、`a['b[$(touch PWN)]']=1` 已會比對並有測試。shell 選用順序、環境清理、專案層變數、沙箱、工具說明、doctor、`sh` 維持範圍與 FR-320-01～07、10 相符。`eval`、`sh -c`、`source <(…)`、`hash -p` 屬 D-220（FR-153-33），不列為本 PR 缺陷。沒有發現無關改動、備份檔或憑證。
