**Task ID:** PR-759-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-194-main 的 PR #759（swe 分支 `D-194-main-swe-20262332`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 734a49265654eb0e44efeabd32b4b683d41e7cbe
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-194-main | /home/ubuntu/Workspace/oh-my-moda/handoff/D-194-main-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/PR.part-01.diff | 1340／116 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-759/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `734a49265654eb0e44efeabd32b4b683d41e7cbe`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-759-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 734a49265654eb0e44efeabd32b4b683d41e7cbe
**Review：** FAIL

- D-194-main｜實作缺陷｜`-c` 腳本後面的引數沒有計入總量上限，約 100 字元的命令就會讓權限判定的記憶體用量逐層加倍，最多 40 層，`ommd` 會因記憶體不足而中止。`protected/inline.rs:112-117` 先以 `outer.vars.replace` 展開腳本與全部引數，之後的 `state.spend(text.text.len())` 只計腳本長度；`vars/replace.rs:62-66` 也沒有長度上限。

### 重現與修正方向

讀碼推得，沒有執行（本單只有唯讀工具）。以單元測試呼叫判定函式即可重現，請先限制測試行程的記憶體：

```
sh -c 'sh -c "$1" _ "$1" "$2$2"' _ 'sh -c "$1" _ "$1" "$2$2"' xxxx
```

1. 第 1 層的 `$1` 是腳本文字，`$2` 是 `xxxx`，兩者都是確定的內容，`contents` 只回一種結果，直接接在一起。
2. 每進一層，腳本文字不變（約 30 字元，連同固定成本約計 130），`$2` 的長度加倍。
3. 40 層合計只用掉約 5,200，遠低於 50,000，因此只有 `MAX_NEST` 會停下來。此時 `$2` 約為 4×2^39 個 `Ch`，記憶體早已耗盡。

`classify_tool_in` 對每個 Bash 命令都呼叫 `protected::check`，所以在詢問使用者之前就會發生，命令內容由模型決定。main 不走訪 `-c` 腳本，沒有這個問題，屬於本 PR 新增。

修正方向：展開後的引數長度也計入同一個總量，而且要在展開過程中就停止，不能等整個字詞組好才檢查；超過時走既有的 `unread` 從嚴處理。另補一個測試，確認上例在 1 秒內結束。

### 其他核對結果

REQ-289 f-3、G 段 `-c` 列、`HOME`／`PWD` 重設與帶重新導向的設定，實作與測試都對得上條文。沒有發現刪減既有斷言、無關檔案、scripts／hooks 改動或憑證。測試結果採用 swe 的紀錄，本次沒有重跑。單上所列的合併單 `D-194-main-merge-platform.md` 不存在，改讀 `handoff/D-194-merge-platform.md`（PR 編號與 head 相同）。

以下不擋合併，可一併處理或列入已知未處理：

1. `sh $X -c 'rm -rf ~'`：`$X` 為空時會執行，但 `invocation` 把 `$X` 當成腳本檔，不檢查後面的 `-c`。PR 的已知未處理沒有列出。
2. `Read`、`Edit` 的 deny／ask 規則共用同一個走訪，現在也會套用到 `-c` 腳本內的檔案。方向是從嚴，但 PR 說明與 usage.md 都沒有寫。
3. `Visitor::unread` 的 `removes` 參數，兩個呼叫點都固定傳 `false`，可以移除。
