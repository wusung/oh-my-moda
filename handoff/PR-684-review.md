**Task ID:** PR-684-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-140 的 PR #684（swe 分支 `D-140-swe-20262293`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 35072676eea63d7551827d7dca9f67f2f0386057
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-684/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-140 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-140-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-684/PR.diff | 1197／55 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-684/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-684/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `35072676eea63d7551827d7dca9f67f2f0386057`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-684-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 35072676eea63d7551827d7dca9f67f2f0386057
**Review：** PASS

摘要：diff 已全部讀完，並對照 backlog D-140、派工單、`fs_command.rs` 全檔、`bash.rs` 與權限閘門的呼叫處。本審查為讀碼，沒有執行測試；測試結果以 CI 與 swe 的 Reply 為準。

驗收對照：雙引號內的 `$`、反引號（含已跳脫）、指令名稱含 `/`、執行檔在工作目錄（含 `--add-dir`、空的與相對的 PATH 元件）或找不到，都回 `Other`，走核准流程。sed 改為白名單掃描，`e`、`w`、`W`、`r`、`R`、`s///e`、`s///w`、`-f`／`--file`（含縮寫、黏寫）與含 `/`、`*` 的備份字尾都不放行；多個 `-e` 合併後才掃描。三個正例有整合測試，確認照常放行。D-134 的路徑範圍與符號連結檢查保留，只放寬引號內的萬用字元與 `~`，與派工單一致。`tokenize_bash()`、`safety_refusal.rs` 行為未改；既有測試只改輔助函式。`docs/notes/swe/D-140.md` 為派工單要求的筆記，沒有無關改動。

以下觀察不擋合併，可由 lead 決定是否另開單：
（一）環境設了 `POSIXLY_CORRECT` 時，GNU 工具遇到第一個非選項引數就停止解析選項，`sed '<腳本>' -e p` 的第一個引數會成為腳本，但 `sed.rs` 的 `scripts()` 只掃描 `-e` 的內容。命令本身無法設定該變數（`X=1 sed …` 不放行），須使用者環境原本就有。
（二）掃描器以 GNU sed 語法為準。標籤讀到行尾的 sed（例如 BSD 系）對 `:a;…` 的切分不同，若要正式支援 macOS 需另行評估。
（三）`find_command()` 以任一執行位元判斷可執行，不是目前使用者的實際權限；PATH 前面有目前使用者不能執行的同名檔時，判定結果可能與 shell 實際執行的檔案不同。
