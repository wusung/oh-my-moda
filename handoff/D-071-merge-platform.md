**Task ID:** D-071
**PR:** #512 https://github.com/wusung/oh-my-moda/pull/512
**分支：** D-071-swe-20262002
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-071-swe-20262002
**Head：** 9758f5e336c28f797282126c47fa85d8aef2c7a7
**標題：** D-071: 背景會話 stop／respawn 送訊號前核對程序身分（防 pid 重用誤殺）
**開立：** task_pr.py 2026-12-20 15:45:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 改動摘要
背景會話 `stop`／`kill`／`respawn` 送 SIGTERM／SIGKILL／killpg 前核對程序身分，避免會話結束後 pid／pgid 被系統重用時誤殺無關程序。commit 9758f5e33。

## Lead 裁決逐條對應
1. 新檔 `commands/background/identity.rs`（mod.rs 依字母序 `mod identity;`）：`parse_starttime`（從最後一個 `)` 後切欄位取第 22 欄）、`start_ticks`（Linux 讀 /proc/<pid>/stat，非 Linux 回 None）、`same_process`（alive 且 starttime 相符；無 pid_start 時 Linux 比對 /proc/<pid>/exe 與 current_exe 的 canonical 路徑，非 Linux 只看 alive）。
2. `BackgroundSessionRecord` 加 `#[serde(default)] pid_start: Option<u64>`；`supervise()` 寫 pid 時一併寫 `pid_start = identity::start_ticks(pid)`。
3. `terminate()`：status != running 或已有 exit_code → 回 false 不送訊號；`same_process` 不符 → 回 false；`killpg` 只在 `pgid == pid`；`wait_gone` 改用 `same_process`。
4. `live_status()`／`is_alive()` 改用 `same_process(pid, self.pid_start)`。
5. stop／respawn 輸出文字與流程未改。

## 測試（crates/oh-my-moda-cli/src/commands/background/identity/tests.rs，需 /proc 的案例在 cfg(target_os = "linux")）
- (a) `reused_pid_is_not_signalled_and_reports_exited`：pid_start=starttime+1、pgid=pid → terminate false，sleep 仍存活
- (b) `stopped_record_is_not_signalled`
- (c) `matching_identity_is_terminated`：terminate true，wait() 拿到被殺的結束狀態
- (d) 同 (a)：`live_status()=="exited"`、`is_alive()==false`
- (e) `parse_starttime_handles_comm_with_spaces_and_parens`
- (f) `old_record_without_pid_start_deserializes`
- 另加 `legacy_record_falls_back_to_executable_check`
測試只對自己 spawn 的 sleep 送訊號。

## 本機驗證
- `cargo check --workspace --tests`：`Finished dev profile ... in 2m 48s`
- `cargo test --workspace --no-fail-fast`：1652 ok、14 FAILED；本單 6 個 identity 測試全部 ok。
- 14 個失敗全是既有問題：d060_max_tokens（cli 3、model 2）、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1。錯誤訊息都是 `no model configured`，由基底已含的 D-064（452c795f8，預設模型不再寫死）帶入。在基底 b2edf9b39 的獨立 worktree 跑同一批測試，各 binary 失敗數完全相同（3／1／5／2／1／2）。
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 437`

## 非 Linux 限制
沒有 /proc，`start_ticks` 回 None，`same_process` 退回只看 alive，所以偵測不到 pid 重用；不過「已結束紀錄不送訊號」與「killpg 只在 pgid == pid」兩項仍然有效。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
