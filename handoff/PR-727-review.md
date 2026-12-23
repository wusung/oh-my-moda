**Task ID:** PR-727-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-219 的 PR #727（swe 分支 `D-219-swe-20262336`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 61f6c6f5a466b670b5c8c14727a015719bc7445e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-727/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-219 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-219-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-727/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-727/PR.part-01.diff | 2356／62 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-727/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-727/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `61f6c6f5a466b670b5c8c14727a015719bc7445e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-727-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 61f6c6f5a466b670b5c8c14727a015719bc7445e
**Review：** PASS

摘要：已讀完兩份 diff，並對照 REQ-153 FR-153-27～32、AC-153-14～19、AC-153-24、REQ-004 FR-004-09 與 worktree 內的解析器及 `loop_.rs` 閘門。本次只做靜態審查，沒有執行測試；測試數字與效能數字引自 PR 說明，未重驗。

核對結果：allow 與 deny／ask 是兩個獨立函式、兩份前綴清單；`Item` 逐一列出，沒有 `_ =>`。deny、ask 保留整串比對，原本擋得住的不會變鬆。10,000 字元上限只影響 allow。寫入目標以 `path_rules` 的 `Edit` 判定，`cd` 之後、變數、萬用字元與連結後的 `..` 都不放行。#721 的檔案規則仍在逐段判定之後套用，只會加嚴。核准工具改寫 Bash 命令後不重驗，符合 FR-004-09（D-222）。crates/ 外只有 `docs/usage.md` 與 `docs/notes/swe/D-219.md`，都與任務相關；測試支援檔的改動只補隔離用環境變數。

非阻擋觀察一（由程式推論，未實測）：bash 5.3 新增 `${ 命令; }` 替換，解析器把它當成一般 `${…}`。`sh` 是 bash 5.3 的系統上，deny `Bash(touch *)` 比對不到 `echo ${ touch f; }` 裡的命令；`allow.rs` 的 `is_harmless` 對 `[[ … ]]` 只檢查 `$(` 與反引號，單引號陣列索引內的 `${ …; }` 也看不出來。`sh` 是 dash 或較舊的 bash 時沒有這種寫法，FR-153-29 也未列出，建議在 D-220 一併處理。

非阻擋觀察二：`permits` 先檢查能否解析，才比對完全相同的規則，所以沒有 `*` 的規則遇到 `echo $'it\'s'` 這類 dash 解讀不完整的命令時不放行。結果偏嚴，不影響安全；FR-153-29 的「完全相同時放行」沒有寫明這個例外，可由 SA 在下次修訂時補一句。

非阻擋觀察三：交接單 D-219-swe-20262336 的 Reply 仍寫「核准工具改寫後重驗 deny」與舊 head `92064cf9e`，與目前程式不同；PR 說明與筆記已更新，以它們為準。
