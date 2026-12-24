**Task ID:** D-187
**PR:** #786 https://github.com/wusung/oh-my-moda/pull/786
**分支：** D-187-swe-20262390
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262390
**Head：** 84f11ea41ed4b4960a1887fa08b7e97e24c1be8c
**標題：** D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰
**開立：** task_pr.py 2026-12-24 19:16:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
ommd 啟動子程序時已移除金鑰變數，但子程序仍可由 `/proc/<ommd 的 PID>/environ` 讀到。每個 ommd 行程現在於 `main` 第一行呼叫 `prctl(PR_SET_DUMPABLE, 0)`，核心因此拒絕其他行程讀取它的環境變數與記憶體。

## 改動
- 新檔 `proc_privacy.rs`；設定失敗時印一行警告後繼續，非 Linux 不變。
- 沙箱的 `mount_check.rs` 改用 `statx`（舊核心用 `name_to_handle_at`）取得掛載編號。Linux 5.13 之前，non-dumpable 的行程讀不到自己的 `/proc/self/fdinfo`，沙箱會拒絕執行所有命令。
- `identity.rs` 只補說明：讀不到 `exe` 的行程視為不同行程，不送訊號。
- `docs/usage.md` 說明範圍、限制與副作用。

## 不是安全邊界
命令仍可能由啟動 ommd 的 shell、設定檔，或 ommd 自己執行的 `git` 等工具取得金鑰；`exec` 到 `main` 之間約數毫秒也讀得到。`gdb`、`strace` 無法附加到 ommd，也不產生 core dump。

## 測試
- 新增 `d187_proc_environ`（14 項）與 `d187_background`（6 項）。讀取類測試在未修正的程式上失敗，修正後全過。
- 本機完整測試與 `cargo check --workspace --tests` 通過；沙箱測試以 `OMMD_TEST_REQUIRE_BWRAP=1` 執行。
- 沒有在舊核心與 macOS 上實跑。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
