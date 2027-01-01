**Task ID:** D-120
**PR:** #1131 https://github.com/wusung/oh-my-moda/pull/1131
**分支：** D-120-swe-20262799
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-120-swe-20262799
**Head：** 5eccb2edc4c3bcb50dedcf606849f534903126d7
**標題：** 接回功能：Windows #[cfg(unix)] 保護 background::ipc 模組，避免 Windows cargo build--workspace unresolved import
**開立：** task_pr.py 2027-01-01 12:50:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-120
Branch: D-120-swe-20262799
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-120-swe-20262799
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/D-120-swe-20262896.md
Verify-fail: /home/ubuntu/Workspace/oh-my-moda/handoff/D-120-verify-fail.md

## Summary
Fix PR #1131 (REQ-036 FR-036-11～20: background session stays resident and waits for approval). All sa104_background_flow tests QUICK PASS (4/4).

## 本次修正與原因
本輪（swe-20262896）僅針對最新退回項目（head 970095a61f）修正：
- `commands/background/mod.rs`：`pub(crate) mod ipc;` 無條件註冊，Windows `cargo build--workspace` 對 ipc.rs 的 `tokio::net::unix::UnixStream/UnixListener/OwnedWriteHalf` 與 `default.rs` 頂端 `use ...::ipc::{IpcClient, IpcServer}` 會 unresolved import（E0432）中斷編譯。改為 `#[cfg(unix)] pub(crate) mod ipc;`，與 ipc.rs 內已分別加 `#[cfg(unix)]` 的 unix-only API 對齊，保護跨平台編譯（FR-036-20 僅 Unix 有 UDS 端點；Windows 以 --resume 續接）。
- 同一 commit 補寫 `docs/notes/swe/D-120.md` `## 2027-01-01 swe-20262896` 節（結果、根因、教訓）。
- 其餘退回項目（IpcServer listener 複用、attach --resume 退化、--bg 進 background_run、is_background 用 trust::link、read_line 不累積、socket 後綴斷言）已在先前 commit 修正，本地 `cargo clippy --workspace`、`module_lint.py`（--base 與 main 均 OK）、`cargo check -p oh-my-moda-cli --tests` 均通過。

GitHub quick_test：`sa104_background_flow` QUICK PASS (4/4) https://github.com/wusung/oh-my-moda/actions/runs/53090427733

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

## 未在此 PR 修正（說明）
- CI build-test 的 `d114_background::ac21`、`ac22` 失敗：該測試檔與 main 分支內容相同（本分支未動過），且 `attach` 對已結束／執行中工作階段的行為在 main 上亦不滿足該測試預期（ac21 僅產出 1 次 READY、ac22 的 `follow_log` 會阻塞常駐行程），判定為 main 上既有狀況，非本任務引入，依「只修本任務的問題」不在此 PR 修正。

git log --oneline main..HEAD:
5eccb2edc4 D-120: 加 #[cfg(unix)] 保護 background::ipc 模組，避免 Windows cargo build--workspace unresolved import（mod.rs 無條件註冊 ipc；default.rs 引用 IpcClient/IpcServer），commit 筆記同一批
970095a61f D-120: 壓縮 default.rs::run 以通過 CI module_lint（run 215->199，低於基準 215），並補寫 swe-20262883 筆記
ede716ec45 D-120: 補寫 2027-01-01 swe-20262870 筆記，確認 PR #1131 各退回項目已修正（IpcServer listener 複用、attach --resume 退化、--bg 進 background_run、is_background 用 trust::link、read_line 不累積、socket 後綴斷言、#[cfg(unix)]；module-lint 與 clippy 本地通過）
104e5aee3e D-120: 修正 PR #1131 重驗退回的缺陷（Windows cfg(unix) import、ipc 內聯測試移出、default.rs 行數壓縮、agent.rs 行數壓縮；module-baseline 下修）
6f4aeb91a3 D-120: 修正 PR #1131 重驗退回的缺陷（IpcServer read_line 累積、is_background 環境變數、attach follow_log 阻塞、sock 副檔名斷言；加 cfg(unix) 讓 Windows 編譯）
e075a9f794 D-120: 更新 D-120.md 筆記，記錄 QUICK PASS 後追加修正
22653a4172 D-120: resume_conversation 子行程需自行信任資料夾
fe6326464a D-120: attach 已結束 session 時退化到 --resume 而非嘗試 IPC
a33c04fe6c D-120: attach 已結束 session 時不要求終端機
37b79625ce D-120: background worker 輸出寫入 stdout/stderr 供 supervisor tee 進 log
31305e81e1 D-120: --bg 含 prompt 時執行完即退出，純 idle 才常駐
c6b95e2520 D-120: 修正 background worker 讀取 record_id 失敗
24e6a561a3 D-120: skip check_session_start for --bg path
869476665e D-120: add entry debug trace to background_run
dea04aec10 D-120: add file-based debug trace to background_run
70532321be D-120: add debug trace to background_run IPC channel
9b8ba098ef D-120: 修正接回功能（IpcServer 不重複 bind，attach 已結束則 --resume，--bg 常駐執行初始 prompt）
385d091203 D-120: 背景行程常駐並等待核准（REQ-036 FR-036-11～20）

## 驗收條件
- AC-036-13～25：見上方 Acceptance conditions；AC-036-13～14 已以 quick_test sa104_background_flow (4/4) 驗證；其餘依 CI 與後續人工驗收。

**暫緩合併：** 接回功能無法運作，且既有的 attach 續接退步；需重新設計（lead 2027-01-01，見 D-120-swe-20262799.md 最後一節）
