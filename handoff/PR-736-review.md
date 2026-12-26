**Task ID:** PR-736-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-225 的 PR #736（swe 分支 `D-225-swe-20262343`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 57a6022444dbc59a265cde513a7b545b055ed3f8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-225 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-225-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-03.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-04.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-05.diff | 5726／473 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `57a6022444dbc59a265cde513a7b545b055ed3f8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-736-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 57a6022444dbc59a265cde513a7b545b055ed3f8
**Review：** FAIL
- D-225｜實作缺陷｜`$'…'` 寫在 `${…}` 內時不解碼，deny、ask、受保護路徑與危險刪除看不到其中的命令（違反 FR-320-08、09）。重現：選用 bash，deny `Bash(touch *)`、bypassPermissions，執行 `echo ${HOME:$'a[\x24(touch x)]'}`。bash 解析時把 `$'…'` 換成 `'a[$(touch x)]'`，再當成位移算式計算而執行 `touch x`；判定結果卻是未命中。原因：`oh-my-moda/crates/oh-my-moda-config/src/bash_script/word.rs:365` 只跳過 `$'…'`，`word.rs:463` 與 `word.rs:439` 的 `math()` 拿未解碼的原文找命令替換，`\x24(` 不會被認成 `$(`；`written.rs` 只在整段展開是 `$'…'` 時解碼，`octal_decoded` 只認三位八進位。同一路徑也涉及 `${a[$'\x24(cmd)']}`、雙引號內的 `"${HOME:$'a[\x24(cmd)]'}"` 與 `$[…]`，`rm -rf /` 與寫入 `.git` 同樣看不到。修正方向：`math()` 之前比照 `index()` 先把 `$'…'` 換成實際字元，並把上述寫法加入 `d225_bash_permissions.rs` 的 `TOUCHING`。

本次判定依據為追查解析與比對程式碼；review tab 無法執行命令，上述重現未實跑。現有測試只涵蓋整個字詞（`[[ $'a[\x24(touch PWN)]' -eq 0 ]]`）與命令開頭索引（`a[$'\x24(bb)']=1`），沒有 `${…}` 內的寫法。

**備註：**
- AC-304-19 選用 bash 的部分未實作：沒有任何規則時 `[[ -f a.txt && 1 -lt 2 ]] && ls` 仍會詢問。REQ-304 FR-304-03 寫明由 D-225 實作與驗收；lead 已在 `handoff/D-225-verify-fail.md` 裁定不阻擋本 PR、待 PM 判定，因此不列 FAIL。行為方向是從嚴。
- `docs/usage.md` 寫 `[[ … ]]` 單獨執行時屬唯讀者免詢問，與上一條的現況不符。
