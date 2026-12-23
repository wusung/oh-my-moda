**Task ID:** D-113（PR #644 併 main 解一處衝突）
**From:** lead
**To:** SA-100 的 swe（分頁 swe-20262290，等編譯名額期間插入；SA-100 的背景測試不要中斷）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-113-swe-20262235（分支 `D-113-swe-20262235`，原 swe 分頁已關，worktree 乾淨）

**Background：** #644 審查 PASS（head 1e1625230）。#660（SA-173）合入 main 後，只有 `oh-my-moda/crates/oh-my-moda-cli/src/setup.rs` 檔首的 `mod` 宣告衝突：一邊新增 `endpoint_trust`，另一邊新增 `gate_notice`。兩行都要保留。

**Steps：**
1. 用 Bash 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-113-swe-20262235 merge main`，貼衝突清單。若衝突不只這一檔，停下並在 Reply 回報，不要硬解。
2. 用 Edit 解衝突：兩行 `mod` 都保留，依字母序放。
3. 用 Bash 查語意衝突並貼輸出：在該 worktree 執行 `rg -n 'endpoint_trust|gate_notice' oh-my-moda/crates/oh-my-moda-cli/src`，並讀 main 這次帶進來的 `setup.rs` 改動，確認 SA-173 的啟動警告與 D-113 的端點信任檢查順序沒有互相蓋掉：未信任的 endpoint 仍須在送出任何請求前結束。
4. 在 worktree 根目錄執行 `python3 -I scripts/py/module_lint.py`。不要為此排隊編譯，由 PR 的 CI 判定。
5. 用 Bash commit 這次合併（訊息以 `D-113: ` 開頭，不用 -c user.name／email），在本單 Reply 寫 commit 與步驟 3 的結論，再於該 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-113` 重推（不給 --title 就沿用原標題；PR 說明若須由 stdin 提供，沿用原說明並補一行「併 main，解 setup.rs 的 mod 宣告衝突」）。最後一行須為 `TASKPR OPEN`。
6. 回到 SA-100，照原步驟繼續。

**限制：** 只解衝突，不改其他內容；不 rebase、不 force、不合併 PR、不直接執行 gh、不移除 worktree。

## Reply
