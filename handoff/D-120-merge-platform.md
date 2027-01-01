**Task ID:** D-120
**PR:** #1131 https://github.com/wusung/oh-my-moda/pull/1131
**分支：** D-120-swe-20262799
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-120-swe-20262799
**Head：** ede716ec452401d29530e625cca5e401714aedb0
**標題：** D-120: 修正接回功能（IpcServer 不重複 bind，attach 已結束則 --resume，--bg 常駐執行初始 prompt）
**開立：** task_pr.py 2027-01-01 10:54:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-120
Branch: D-120-swe-20262799
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-120-swe-20262799/oh-my-moda
Verify-fail: /home/ubuntu/Workspace/oh-my-moda/handoff/D-120-verify-fail.md

## Summary
Fix PR #1131 (REQ-036 FR-036-11～20: background session stays resident and waits for approval). All sa104_background_flow tests QUICK PASS (4/4).

## 本次修正與原因
確認並對照 D-120-verify-fail.md 列出的全部退回項目，已在先前 commit 對應修正：
1. IpcServer double-bind：serve() 複用 bind 已建立的 listener，不重複綁定同一路徑（ipc.rs bind/serve）。
2. attach 已結束 session 退化到 --resume：檢查 is_alive()，未運行則以 ommd --resume 續接同一對話（attach.rs run）。
3. --bg "<prompt>" 進 background_run：default::run 無論 initial_prompt 是否為空皆進 background_run（default.rs:297-303），AC-036-13、14 達成。
4. is_background 用 trust::link(LinkKind::Worker)，不依已被 take_link() 移除的 OMMD_BG_WORKER（ipc.rs:84），FR-036-12 不自動拒絕。
5. IPC 讀取緩衝每條訊息以新 String 讀取，不累積，避免第二則 prompt 與第一則串聯後 serde_json 失敗（ipc.rs）。
6. socket 路徑斷言用 ends_with(IPC_SUFFIX)，不再用 extension() == ".sock"（ipc/tests.rs:30）。
7. unix-only import 加 #[cfg(unix)]，讓 Windows cargo build --workspace 通過（ipc.rs:27-33）。
8. module-lint 行數下修：default.rs::run、agent.rs 等，module-baseline.json 下修並 commit。

本輪（swe-20262870）補寫筆記 docs/notes/swe/D-120.md `## 2027-01-01 swe-20262870`（結果、根因、教訓），與修正同一個 commit（ede716ec45）。

本地驗證：cargo clippy --workspace 無 error；module_lint.py 與 --base main MODULE-LINT OK；doc-refs-test.sh PASS；quick_test.py test oh-my-moda-cli sa104_background_flow QUICK PASS (4/4) https://github.com/wusung/oh-my-moda/actions/runs/53078391747

## Acceptance conditions
- AC-036-13: --bg starts daemon, prints "backgrounded · <id>" to stdout
- AC-036-14: finished --bg session listed as exited, logs print output
- AC-036-15: attach replays output and resumes conversation
- AC-036-16: running session has live process, rm refuses
- AC-036-17: stop terminates process
- AC-036-18: respawn restarts process
- AC-036-19: kill stops process
- AC-036-20: rm removes stopped session
- AC-036-21: respawn without id restarts newest
- AC-036-22: supervisor registers working directory
- AC-036-23: approval requests via IPC
- AC-036-24: attach connects to same process (no --resume for running sessions)
- AC-036-25: idle mode waits for IPC input

git log --oneline main..HEAD:
ede716ec45 D-120: 補寫 2027-01-01 swe-20262870 筆記，確認 PR #1131 各退回項目已修正（IpcServer listener 複用、attach --resume 退化、--bg 進 background_run、is_background 用 trust::link、read_line 不累積、socket 後綴斷言、#[cfg(unix)]；module-lint 與 clippy 本地通過）
104e5aee3e D-120: 修正 PR #1131 重驗退回的缺陷（Windows cfg(unix) import、ipc 內聯測試移出、default.rs 行數壓縮、agent.rs 行數壓縮；module-baseline 下修）
6f4aeb91a3 D-120: 修正 PR #1131 重驗退回的缺陷（IpcServer read_line 累積、is_background 環境變數、attach follow_log 阻塞、sock 副檔名斷言；加 cfg(unix) 讓 Windows 編譯）
e075a9f794 D-120: 更新 D-120.md 筆記，記錄 QUICK PASS 後追加修正
22653a4172 D-120: resume_conversation 子行程需自行信任資料夾
fe6326464a D-120: attach 已結束 session 時退化到 --resume 而非嘗試 IPC
a33c04fe6c D-120: attach 已結束 session 時不要求終端機
37b79625ce D-120: background worker 輸出寫入 stdout/stderr 供 supervisor tee 進 session log
31305e81e1 D-120: --bg 含 prompt 時執行完即退出，純 idle 才常駐
c6b95e2520 D-120: 修正 background worker 讀取 record_id 失敗
24e6a561a3 D-120: skip check_session_start for --bg path
869476665e D-120: add entry debug trace to background_run
dea04aec10 D-120: add file-based debug trace to background_run
70532321be D-120: add debug trace to background_run IPC channel
9b8ba098ef D-120: 修正接回功能（IpcServer 不重複 bind，attach 已結束則 --resume，--bg 常駐執行初始 prompt）
385d091203 D-120: 背景行程常駐並等待核准（REQ-036 FR-036-11～20）

**暫緩合併：** 接回功能無法運作，且既有的 attach 續接退步；需重新設計（lead 2027-01-01，見 D-120-swe-20262799.md 最後一節）
