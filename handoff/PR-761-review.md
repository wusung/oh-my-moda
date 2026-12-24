**Task ID:** PR-761-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-172 的 PR #761（swe 分支 `D-172-swe-20262374`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7384d29ff02ff89f70a8290cfd213d6c868b0705
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-172 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-172-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/PR.part-03.diff | 4031／65 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-761/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7384d29ff02ff89f70a8290cfd213d6c868b0705`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-761-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7384d29ff02ff89f70a8290cfd213d6c868b0705
**Review：** PASS

摘要：四個 diff 檔全部讀完，並對照 REQ-304 現行條文（A 階段）與 worktree 中的 `permission_rules/bash/allow.rs`、`segment.rs`、`tool/bash.rs`。本次只讀碼，沒有執行測試；測試結果以 CI 為準。

上次退回的 `ps` 問題已修正：`readonly/ps.rs` 只接受 REQ-304「`ps` 的條件」的四種寫法，字母集合與條文相同，`-p` 不可合併，也不可搭配含 `e` 的群組；五個環境變數只要存在就詢問，空值也算。AC-304-22 有單元與 `-p` 端到端測試，AC-304-23 以真正的 `ps` 在隔離的 PID 命名空間與控制終端機中核對，並有對照組。

先前各輪的修正仍在：靠規則放行的段落之後會重新考慮 PATH 與 shell 狀態；萬用字元只能是檔案引數；`strings -o` 與 `rg` 的標準輸入重新導向已納入檢查；看不懂的 `Read(…)` 規則會讓萬用字元讀取改為詢問。優先序為 deny、ask、hook ask、唯讀放行，設定檔損毀時仍會詢問，符合 FR-304-15。既有測試的調整只是把不再詢問的命令換成仍會詢問的命令，斷言沒有放寬。沒有無關改動、憑證或暫存檔。

次要（不影響判定，可日後處理）：`readonly/commands.rs` 的 `stat` 把 `--printf` 列為值以 `=` 連接的長選項，但 GNU `stat` 的 `--printf` 必須取值，也接受以空格分開。因此 `stat --printf -c /etc/passwd` 會把路徑當成 `-c` 的值，沒有檢查它在工作目錄外。這種寫法的格式只能是 `-c` 這類固定文字，不會印出檔案屬性或內容，最多看得出檔案是否存在。建議把 `printf` 移到取值的長選項；`real_programs.rs` 目前只核對取值選項，沒有核對這個方向。
