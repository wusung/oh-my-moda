**Task ID:** PR-512-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-071 的 PR #512（swe 分支 `D-071-swe-20262002`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 47cb18c7749ad585635b320099e684d61be82e80
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-512/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-071 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-071-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-512/PR.diff | 231／22 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-512/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-512/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `47cb18c7749ad585635b320099e684d61be82e80`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-512-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 47cb18c7749ad585635b320099e684d61be82e80
**Review：** FAIL
- D-071｜實作缺陷｜process.rs:43 `record.pgid.filter(|g| *g == pid && ...)` 的前提「supervisor 為群組 leader」不成立：Cargo.lock 鎖定 daemonize 0.5.0，其 execute_child（~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/daemonize-0.5.0/src/lib.rs:374-379）先 setsid 再 fork 一次、由孫程序繼續執行，所以 supervise() 所在程序的 pgid＝已結束的中間程序 pid，不等於 supervisor pid。結果正式環境每筆紀錄都不會走 killpg，只會 kill(supervisor pid)；supervise() 沒有處理訊號、也不會轉送給子程序，用 Command 啟動的 worker ommd 因此存活成孤兒。stop／kill／respawn 原本會停掉整個群組（supervisor＋worker），改動後退化，不再停 worker（respawn 會讓新舊 worker 同時跑）。測試 (a)(c) 用 pgid＝pid 或 None 建構紀錄，沒有覆蓋實際 daemonize 拓撲，所以沒抓到。建議改法：身分核對通過後，用 `libc::getpgid(pid)` 取 supervisor 目前的 pgid，等於 record.pgid（且 >1、≠ own_group）才 killpg；同時補一個測試，讓 pgid≠pid 的 leader 也能整組停止，或依 daemonize 的二次 fork 拓撲建構紀錄。

其餘部分核對過，沒有問題：identity.rs 的 parse_starttime 用最後一個 `)` 後的第 20 個欄位（索引 19），對應 field 22，正確；pid_start 有 `#[serde(default)]`，舊紀錄可以相容；BackgroundSessionRecord 有 derive Default，其他建構處不受新欄位影響；wait_until 仍使用 Instant，不會產生未使用 import；live_status／is_alive 改用 same_process，符合裁決；沒有無關改動、scripts／hooks、憑證或暫存檔。docs/notes/swe/D-071.md 屬 swe 筆記，與任務相關。另外記一個非阻擋觀察：沒有 pid_start 的舊紀錄依賴 /proc/<pid>/exe 與 current_exe 相同；ommd 升級或替換二進位後，exe 會指向「(deleted)」路徑，canonicalize 失敗，舊 session 會被判為已結束而無法 stop，建議在交接說明中註記。
