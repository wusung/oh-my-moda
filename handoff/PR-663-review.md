**Task ID:** PR-663-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-150 的 PR #663（swe 分支 `D-150-swe-20262275`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** da2441397391404c3b0b9cbf9d72011f59105d3b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-150 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-150-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/PR.part-01.diff | 459／943 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-663/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `da2441397391404c3b0b9cbf9d72011f59105d3b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-663-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** da2441397391404c3b0b9cbf9d72011f59105d3b
**Review：** PASS

審查方式：讀完兩份 diff，對照 D-150、D-197（含追加範圍 D-233）派工單，並用 Read／Grep 查任務 worktree（未核對其 HEAD）。沒有執行編譯或測試；測試、連跑與殘留數據都引自 swe 的紀錄。

範圍：改動只有整合測試與兩份 swe 筆記，沒有改 `src/`、scripts 或 hooks。大量刪除是重複的 PTY 程式碼移入 `tests/common/pty.rs`，PR 說明已寫理由。diff 內沒有刪除 `#[test]`；減少的 `assert` 是開 PTY、fork 的檢查，以及改寫成 `panic!` 的逾時檢查。

正確性：兩端開啟時即帶 `O_CLOEXEC`，從端名稱用 `ptsname_r`。`PtyChild` 只在子行程尚未回收時對其行程群組送 SIGKILL 並回收，不會誤送到重用的 pid。仍用一般 `Child` 的 PTY 測試檔保留原有的 `Drop` 清理。`sa314_support` 的 `PR_SET_PDEATHSIG` 綁定建立子行程的執行緒；呼叫端都在測試執行緒啟動並等待，不會提早終止。`OMMD_TRUST_WORKSPACE=1` 在衝突檔中都保留。

自動檢查項目：`sa064_login_cancel.rs` 的疑似憑證是既有的假值 `sk-fake-sa064-…`，不是憑證；crates/ 外的兩個檔是任務筆記。

不阻擋合併的事項：`src/` 內 3 個單元測試檔仍用 `openpty`，PR 說明已列為未涵蓋，派工單也排除。`background_writer_cannot_race_the_cleanup` 要有 `taskset`、`chrt` 才有較高的偵測率，缺少時測試仍會通過，但抓到競爭的機率會降低。合併 main 後的最新 head 沒有重跑整個 workspace，以 CI 結果為準。
