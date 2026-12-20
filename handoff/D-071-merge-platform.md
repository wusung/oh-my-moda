**Task ID:** D-071
**PR:** #512 https://github.com/wusung/oh-my-moda/pull/512
**分支：** D-071-swe-20262002
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-071-swe-20262002
**Head：** 794d803090e834dbbf0a34fd81c6a350b69b7ac3
**標題：** D-071: 背景會話 stop／respawn 送訊號前核對程序身分（防 pid 重用誤殺）
**開立：** task_pr.py 2026-12-20 17:41:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-071
**分支：** D-071-swe-20262002
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-071-swe-20262002

## 本次修正（回應 PR #512 review FAIL）
- **問題**：舊條件 `record.pgid.filter(|g| *g == pid ...)` 假設 supervisor 是群組 leader。但 Cargo.lock 鎖定的 daemonize 0.5.0 在 `execute_child` 中先 setsid 再 fork 一次，所以 supervisor 的 pgid＝已結束的中間程序 pid，正式環境不會走 killpg，worker 會成為孤兒。
- **修正**（`process.rs`）：改為 `libc::getpgid(pid) == record.pgid`（pid 已先通過 `same_process` 身分核對）且 `>1`、不等於自身群組時才 killpg，否則只 kill(pid)。已驗證的 supervisor 仍是該群組成員，群組號碼就不會被核心重用，因此 killpg 不會打到無關程序。
- **新增測試**（`identity/tests.rs`）：
  - `non_leader_supervisor_stops_whole_group`：用 `process_group` 建「leader（代表 worker）＋非 leader 成員（代表 supervisor，紀錄 pid）」，terminate 後兩者都被終止。把修正還原成舊條件後，此測試 FAIL（worker 存活，30 秒後才結束），證明能抓到本缺陷。
  - `foreign_group_is_not_signalled`：紀錄 pgid 指向 pid 不屬於的群組時，只終止 pid，另一個群組存活。
- stop／kill／respawn 的輸出與流程未改。

## Commits（main..HEAD）
```
794d80309 D-071: killpg 改核對 supervisor 目前 pgid（daemonize setsid 後再 fork，supervisor 非 leader）
47cb18c77 Merge origin/main into D-071-swe-20262002（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
9758f5e33 D-071: 背景會話 stop／respawn 送訊號前核對程序身分（starttime／exe），已結束紀錄不送訊號
```

## 本機驗證
- `cargo check --workspace --tests`：Finished `dev` profile
- `cargo test -p oh-my-moda-cli identity`：8 個 identity 測試全部 ok
- `cargo test --workspace --no-fail-fast`：1662 passed、14 failed。這 14 個失敗與前一輪、基底完全相同（d060_max_tokens cli 3／model 2、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1），原因是 `no model configured`，屬既有問題（D-064 帶入），與本單無關；sa104 在 `--bg -p` 第一步的輸出就失敗，沒有執行到 stop／terminate。
- `module_lint.py`：MODULE-LINT OK 439

## 驗收條件（沿用原 PR）
(a) pid 重用時不送訊號、程序存活；(b) 已停止的紀錄不送訊號；(c) 身分相符時終止；(d) 重用時 live_status＝exited、is_alive＝false；(e) comm 含空白與括號時能正確解析；(f) 沒有 pid_start 的舊紀錄能正常反序列化；新增：supervisor 不是 leader 時停止整個群組（含 worker）。

## 非 Linux 限制
沒有 /proc 時 `start_ticks` 回 None，偵測不到 pid 重用；「已結束紀錄不送訊號」與「killpg 前核對 getpgid」兩項仍有效。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #512 3319376acecae8a68ecd08f97be9d7874a21f7a1（pr_merge.py）
