**Task ID:** D-113（PR #644 併 main 解一處衝突）
**From:** lead
**To:** D-131 的 swe（分頁 swe-20262284，等測試期間插入；D-131 的背景測試不要中斷）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-113-swe-20262235（分支 `D-113-swe-20262235`，原 swe 分頁已關，worktree 乾淨）

**Background：** #675（D-180，核准提示過濾）合入 main 後，#644 只有 `oh-my-moda/crates/oh-my-moda-cli/src/commands/ultrareview.rs` 檔首的 `use` 衝突：D-113 加 `oh_my_moda_config::trust`，D-180 加 `oh_my_moda_agent::prompt_text::prompt_text`。兩行都要保留。

**Steps：**
1. 用 Bash 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-113-swe-20262235 merge main`，貼衝突清單。若不只這一檔，停下並在 Reply 回報，不要硬解。
2. 用 Edit 解衝突：兩行 `use` 都保留，依 rustfmt 的順序排。
3. 用 Bash 與 Read 查語意並貼證據：該檔的信任詢問仍用 `prompt_text` 轉換資料夾路徑（D-180），信任判定與寫入走 `trust` 模組（D-113），兩者都還有被使用，沒有多餘的 `use`。
4. 在 worktree 根目錄執行 `python3 -I scripts/py/module_lint.py`；`cargo fmt` 不佔編譯名額，對該檔做格式檢查並貼輸出。不要為此排隊編譯，由 PR 的 CI 判定。
5. 用 Bash commit 這次合併（訊息以 `D-113: ` 開頭，不用 -c user.name／email），在本單 Reply 寫 commit 與步驟 3 的結論，再於該 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-113` 重推（標題沿用；PR 說明沿用原內容，補一行「併 main，解 ultrareview.rs 的 use 衝突」）。最後一行須為 `TASKPR OPEN`。
6. 回到 D-131，照原步驟繼續。

**限制：** 只解衝突，不改其他內容；不 rebase、不 force、不合併 PR、不直接執行 gh、不移除 worktree。

## Reply
**2026-12-23 swe-20262284：衝突已解，commit `8ff4e18c7`（分支 D-113-swe-20262235），接著重推 PR #644。**
- 衝突清單：只有 `oh-my-moda/crates/oh-my-moda-cli/src/commands/ultrareview.rs`；兩行 `use` 都保留（13 行 `prompt_text`、14 行 `trust`）。
- 語意（讀碼）：61 行信任詢問仍用 `prompt_text(...)` 轉換資料夾路徑；52 行 `trust::is_trusted(dir)` 判定、72 行 `trust::remember(home, dir)` 寫入。檔內 `use` 都還有被使用。
- `MODULE-LINT OK 662`。`rustfmt --check`：`use` 區塊沒有差異；該檔其他位置有差異（原有的長行寫法，不是這次造成），未改。
- 沒有在本機編譯或測試，由 PR 的 CI 判定。

**Done：** lead 2026-12-23。#644 於 09:04 合入 main（8ac25debd）。沒有後續工作。
