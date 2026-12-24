**Task ID:** PR-761-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-172 的 PR #761（swe 分支 `D-172-swe-20262374`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2ac18c1968d3ae272bdb8cf7fb0c0942f5748033
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-172 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-172-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-02.diff | 3724／63 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2ac18c1968d3ae272bdb8cf7fb0c0942f5748033`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-761-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2ac18c1968d3ae272bdb8cf7fb0c0942f5748033
**Review：** FAIL

- D-172｜實作缺陷｜`strings -o <外部檔案>` 不詢問就讀出工作目錄外的檔案，違反 FR-304-11。`readonly/commands.rs:211` 把 `o` 列為取值的短選項（`"enostTU"`），但 binutils 的 `-o` 不取值，是 `--radix=o` 的別名。`options::parse` 因此把 `strings -o ../../out/o.txt`、`strings -o /etc/passwd`、`strings -o ~/.ssh/id_rsa` 的路徑當成選項的值，既不放進 `operands`，也不放進 `paths`，`scope.content` 完全沒有檢查。寫明路徑的 `Read(路徑)` 規則不受影響：`permission/bash_files/commands.rs:74` 的 `strings` 取值選項是 `"TUenst"`，沒有 `o`，兩份清單不一致。修正：`o` 移到不取值的 `flags`，補上這幾個命令的測試，並逐一核對其他命令的取值選項與手冊一致。
- D-172｜實作缺陷｜`ls | rg L1 </dev/null` 不詢問就搜尋整個目前目錄，可讀出被 deny `Read` 的檔案，違反 FR-304-19。`readonly.rs` 的 `search` 只要 `piped` 為真且沒有路徑就略過 `scope.tree(".")`，但 `</dev/null` 取代了管線的標準輸入，而 `syntax.rs` 的 `redirect` 對 `/dev/null` 回傳 `None`，`Stage` 沒有留下這項資訊。`rg` 的標準輸入不是檔案、管線或 socket 時會改為搜尋目前目錄。修正：這一段有任何標準輸入重新導向時，不視為讀取管線，並補上搭配 deny `Read(./secret.txt)` 的測試。

依據：第一點以 `/usr/bin/x86_64-linux-gnu-strings` 內含的選項字串 `adfhHn:wot:e:T:s:U:Vv0123456789`（`o` 之後沒有冒號）與說明文字「-o  An alias for --radix=o」核對。第二點依讀碼與 `rg` 判斷標準輸入的已知行為，未實際執行。本次審查只有唯讀工具，兩點都沒有執行 ommd 重現。

現有測試沒抓到第一點的原因：隨機測試的 ` -o z` 片段只搭配不存在的 `z`，沒有把外部檔案放在取值選項之後。建議加入「每個取值的短選項＋外部檔案」的組合，並確認放回舊寫法時會失敗。

其餘核對：上一輪退回的 `printf %n` 與看不懂的 `Read(…)` 規則搭配萬用字元，程式碼與測試都已涵蓋；含隱形字元的命令改為詢問，字元定義與 D-180 共用。未發現與任務無關的改動、暫存檔、憑證或 scripts／hooks 改動。
