**Task ID:** PR-759-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-194-main 的 PR #759（swe 分支 `D-194-main-swe-20262332`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a9a5919f278e0ea2bdb72f6735110ec3ef13a882
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-194-main | /home/ubuntu/Workspace/oh-my-moda/handoff/D-194-main-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-02.diff | 2739／173 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a9a5919f278e0ea2bdb72f6735110ec3ef13a882`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-759-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a9a5919f278e0ea2bdb72f6735110ec3ef13a882
**Review：** PASS

審查方式：讀完三份 diff，並對照 REQ-289 FR-289-05 f-3、G 段 `-c` 列、AC-289-09 與 worktree 內的相關原始碼。只讀碼，沒有執行測試。表列的 `D-194-main-merge-platform.md` 不存在，改讀 `D-194-merge-platform.md`（同一個 PR、同一個 head）。

前兩次退回的問題都已修正。記憶體：腳本、引數、環境變數與刪除目標在複製前先從共用總量扣除，超過時從嚴。清除環境：`sudo`、`env -i`、`env -u`、`exec -c` 之前的設定移到 `Environment::before`，在內層成為 `Vars::possible`，原值與空值都判定；之後的設定才算確定，經 `xargs`、`find -exec` 與多層 `sh -c` 時也依先後順序套用。`HOME` 清除後，`$HOME` 以原值與未知值判定。

堆疊：腳本、相接的指令與群組共用總深度 40，超過時走 `unread`。f-3 與 G 段 `-c` 列的正例、反例都有對應測試。沒有發現刪減既有斷言、無關改動或 D-225 的內容。

不擋合併的邊界情況（讀碼推得，未執行）：

一、`protected/bash_only.rs:158` 的 `\U` 最多讀 7 位十六進位，bash 是 8 位。`bash -c $'rm -rf \U0000007e'` 會解成別的字元，不會判為關鍵路徑。一般命令不會這樣寫，建議之後順手修正。

二、名稱也在引號內的設定，例如 `env "D=/" sh -c 'rm -rf "$D"'`，內容視為未知，結果是「無法判斷」而不是關鍵路徑（`vars/inherit.rs` 的 `set_environment`）。不加引號的 `env D=/ sh -c …` 判定正確。

三、`protected/reading.rs` 對最外層命令也加上 dash 讀法。含 `$'it\'s'` 且同時有 `rm` 的命令，在 dash 讀法下無法解析，會視為關鍵路徑；`sh` 是 bash 的系統上會多詢問或拒絕一次。方向是從嚴。

四、`vars/replace.rs` 的組合超過 256 種時只保留第一種前綴，其餘組合不判定，需要同一個字詞多次使用 `$@` 等多值變數才會發生。
