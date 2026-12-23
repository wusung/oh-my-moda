**Task ID:** D-187-predispatch
**標題：** D-187 派工前須納入的事項（寫正式交接單時引用本檔）
**From:** lead
**To:** lead
**Background:** swe-ommd 正以 `prctl(PR_SET_DUMPABLE, 0)` 試跑 D-187，成果不進系統。以下為讀碼推論，都沒有實測。

1. 採用後，`ommd` 的 `/proc/<pid>/` 改屬 root，同一使用者的其他程序讀不到它的 `cwd`、`exe`、`environ`。
2. 受影響的流程腳本：
   - `scripts/wt-cleanup.sh` 第 58、68 行（`in_use`）以所有行程的 `cwd` 判斷 worktree 是否使用中。讀不到時只剩 herdr 回報的 `cwd`，可能誤判為沒人使用。
   - `scripts/py/wt_target_gc.py` 第 78～96 行會略過讀不到 `cwd` 的行程，同樣可能誤判；`exe` 也用來辨識孤兒 `ommd`。
3. 產品內 `commands/background/identity.rs` 讀 `/proc/<pid>/exe` 的後備判斷，backlog 已要求確認。
4. `prctl` 的設定在 `execve` 時重設，子程序本身不受影響；須確認重新執行自己（背景、`respawn`）的路徑每次都有設定。

**派工條件：** 採用 `prctl` 時，先實測第 2 點；確認會誤判，就先開 coordinator 單修好兩支腳本，再部署含 D-187 的版本。改用 PID namespace 則不受第 2 點影響，但 `ps`、`kill` 的行為會變。

## Reply
**Done：** 筆記已記錄，正式派 D-187 時納入交接單。
