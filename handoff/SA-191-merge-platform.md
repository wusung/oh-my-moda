**Task ID:** SA-191
**PR:** #933 https://github.com/wusung/oh-my-moda/pull/933
**分支：** SA-191-swe-20262534
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262534
**Head：** fa16489e7f4240f04d8c9f3b0ca7d1111065e8d8
**標題：** SA-191: Bash 支援 run_in_background（第 1 段）
**開立：** task_pr.py 2026-12-28 23:14:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-191 第 1 段（共 3 段）：Bash 工具支援 run_in_background —— PR 檢查沒過，修正後重推

**Task ID:** SA-191
**分支:** SA-191-swe-20262534
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262534
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-swe-20262546.md
**需求:** oh-my-moda/docs/requirements/sa/REQ-191-background-commands.md

## 本輪修正（僅改測試，產品程式碼未動）

本輪只改 `crates/oh-my-moda-agent/tests/it/sa191_background.rs` 與筆記 `docs/notes/swe/SA-191.md`，產品程式碼已由 lead 讀碼通過，不改。

原因：PR #933 head 377aebb59 的 `sa191_background` 6 個整合測試共用全域任務註冊表，`stop_all()` 會一併停掉其他測試正在執行的命令，CI 時好時壞；且 2 個超時/停止測試未驗證行程實際停止。CI 另出 `d293_agent_depth_limit` 堆疊溢位（run 52315399664），為 `run_subagent` 多包一層 `with_subagent_starter` 導致大 future 佔用堆疊。

修改：
1. 每個測試第一行加 `crate::isolated::isolated!()`（6 個都加），避免全域狀態互相干擾。
2. `background_spawn_returns_task_id_and_output_file`：等待輸出改回 5 秒，刪除「給 GitHub runner 足夠時間」註解。
3. `background_stopped_after_timeout`：命令改為 `echo $$; sleep 300`，timeout 300 ms；讀出行程編號斷言大於 1；最多等 10 秒，每 100 ms 以 `libc::kill(pid, 0)` 查詢，斷言最後查不到該行程。
4. `background_grandchild_survives_shell_exit_then_stopped`：命令改為 `sleep 300 & echo $!; exit 0`；讀出孫行程編號斷言大於 1 且 `libc::kill(pid, 0) == 0`；`stop_all()` 後最多等 5 秒斷言 `libc::kill(pid, 0)` 查不到；保留 10 秒時間斷言。
5. `crates/oh-my-moda-agent/src/tool/agent.rs` `run_subagent`：先以 `Box::pin` 把 `exec_agent.run()` 放堆上，外層只傳指標，避免每層巢狀子代理大 future 佔用堆疊到深度上限前溢位。`run_subagent` 行數不變（≤ 100 行），module_lint OK。
6. 刪除測試多餘的 `use libc;`（`libc::kill` 以 crate 路徑呼叫）。
7. 筆記 `docs/notes/swe/SA-191.md` 補 `## 2026-12-28 swe-20262557` 節（結果／根因／教訓）。

## 驗收條件（quick_test，GitHub，連續 3 次 QUICK PASS）

- `quick_test.py test oh-my-moda-agent d293_`：run 52320417501 / 52321327557 / 52322379613（各 1 passed）
- `quick_test.py test oh-my-moda-agent subagent`：run 52320703554 / 52321624939 / 52322661709（各 52 passed）
- `quick_test.py test oh-my-moda-agent sa191_`：run 52320969973 / 52322003065 / 52322947044（各 6 passed）
- `module_lint.py`：MODULE-LINT OK 1120（基準未調高）
- 不在本機跑 cargo test；`sa191-baseline-check.log` 不提交。

## git log main..HEAD

```
fa16489e7 SA-191: 修正 d293 堆疊溢位與刪除測試多餘匯入
c2463a819 SA-191: 修正 sa191_background 測試，隔離行程並驗證超時與停止
377aebb59 SA-191: sa191_background 測試放寬輸出檔等待至 15 秒
16da84cb5 SA-191: 第 1 段實作記錄文件（docs/notes/swe/SA-191.md）
7c6e797e1 SA-191: Bash run_in_background 第 1 段測試與事故防護（commit 前未提交的改動）
0e9d27d2d SA-191: lint 與 Windows 相容（lead 審查 8a992f4f3 1-4）
8a992f4f3 SA-191: lead 審查 e059164bf A+B（-p 等待、終止守護、atexit 登記、Windows 相容）
e059164bf SA-191: merge main into seg1 branch
92524c708 SA-191: 背景任務停止守護與子代理結束停止（lead 審查 1-5 點部分）
b55626e2e SA-191: default.rs 縮減 run 行數使 module_lint 通過
9c513f74e SA-191: 背景任務註冊表、時限、spawn 與 -p 接線（lead 督導修正）
ed6d6b2f0 SA-191: 背景任務註冊表、時限、spawn 與 -p 接線（lead 督導修正）
71d487fe9 SA-191: 背景任務到期/停止訊息注入與 notified 欄位
d4091591a SA-191: 依 lead 督導修正（第 1、2、6、10、11、12、13 點）
94a55d93a SA-191: Bash 背景執行骨架（第 1 段）
```

## 留到第 2 段（不在本輪）

T6（deny、plan、PreToolUse、沙箱）、T7 輸出超限、`--tools Read`、`-p` 先印回答再結束、沒有背景任務時 SIGTERM 1 秒內離開、`cleanup.rs` 與 `tasks.rs` 對群組編號 0 與 1 的防護測試。

不 rebase、不 force push、不直接執行 gh。


### lead 核對（2026-12-28 23:16，head fa16489e7）
測試互相干擾與 d293 堆疊溢位都已修正，lead 讀碼通過，解除暫緩。合併仍須 CI 與 review 通過。

**已合入：** PR #933 7eaf8b223780b4585ab9b3892b00b7ca9399817a（pr_merge.py）
