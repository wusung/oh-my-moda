**Task ID:** PR-441-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-039 的 PR #441（swe 分支 `D-039-swe-20261903`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f527c8f733a8bbaf530fcaf4e470c77402b432d0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-441/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-039 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-039-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-441/PR.diff | 60／29 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-441/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-441/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f527c8f733a8bbaf530fcaf4e470c77402b432d0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-441-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f527c8f733a8bbaf530fcaf4e470c77402b432d0
**Review：** PASS

D-039 審查摘要：改動只限 crates/oh-my-moda-agent/src/tool/todo.rs 與 todo/tests.rs，自動檢查各項都是「無」。TodoWrite 從 unit struct 改成持有 Option<TodoContext>；正式路徑 new()（agent.rs:122、159 是僅有的建構點）在 context 為 None 時，每次 invoke 照舊讀 OMMD_SESSION_ID，並用 SessionStore::with_default_dir()（呼叫當下才解析 OMMD_SESSIONS_DIR），執行期行為不變。解析邏輯抽成 resolve_session()，錯誤訊息與檢查順序都和原本相同：未設定、空字串、UUID 無效。唯一差異是 store 在驗證 id 前就建立，但只是建構 PathBuf，沒有副作用。測試全部改用 with_context 注入各自的 TempDir＋Uuid，移除 unsafe env::set_var，消除了測試平行執行時互相覆寫環境變數的競態，符合任務目標。空 id 測試改名為 empty_session_id_errors，仍斷言錯誤訊息含 OMMD_SESSION_ID，保留原本涵蓋的範圍。沒有 unwrap 用在使用者輸入上，沒有錯誤被吞掉，也沒有與任務無關的改動。本任務屬 defect，沒有 REQ 編號。
