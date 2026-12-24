**Task ID:** PR-742-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-228 的 PR #742（swe 分支 `D-228-swe-20262353`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 469f2c1d087f48a01dd1d1995b8fdba79ca2d3d3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-742/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-228 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-228-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-742/PR.diff | 557／105 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-742/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-742/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `469f2c1d087f48a01dd1d1995b8fdba79ca2d3d3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-742-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 469f2c1d087f48a01dd1d1995b8fdba79ca2d3d3
**Review：** PASS

摘要：已讀完整 diff、REQ-189 FR-189-16 與 AC-189-13～16，並對照 worktree 內的 `worktree_access.rs`、`enter_worktree_tool.rs`、`exit_worktree_tool.rs`、`setup.rs`。本次只讀碼，沒有執行測試；測試結果以 CI 與交接單 Reply 為準。

AC-189-13、14：`path` 先 canonicalize，再核對 `.claude/worktrees` 解析後在 toplevel 內、目標在其內；任一步失敗視為外部，`-p` 拒絕。AC-189-15：`git worktree add` 之前檢查父目錄、完整目標與狀態檔；斷掉的連結、名稱中間層的連結、不存在的部分含 `..` 都回傳錯誤，不留目錄與分支。AC-189-16：`--worktree` 共用 `new_worktree`，狀態檔以庫根比對；同意進入外部 worktree 而狀態檔位置在專案外時不寫入，並在訊息說明。檢查後的 git、狀態檔、切換目錄都使用同一個解析後的路徑。

改動範圍與任務相符：`docs/usage.md`、`docs/notes/swe/D-228.md` 為交接單要求；狀態檔本身是連結時也拒絕，屬同一個寫入專案外的問題，合理。

不阻擋合併的觀察：成功訊息（`Switched to existing worktree`、`Created worktree`）的路徑仍以 `display()` 原樣輸出，與修正前相同，只有錯誤訊息經 `quoted` 處理。讀取端（`state_worktree_root`、`ExitWorktreeTool`）仍會跟隨連結讀取專案外既有的狀態檔，此時寫入隔離可能綁到別的目錄；這是既有行為，交接單明列不在本單處理，swe 已在 Reply 回報，狀態檔內容驗證已登錄 D-235。
