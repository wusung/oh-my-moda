**Task ID:** SA-104
**PR:** #411 https://github.com/wusung/oh-my-moda/pull/411
**分支：** SA-104-swe-20261820
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261820
**Head：** ea3288c566e9d84d6b31b8fbb954dc189672d73b
**標題：** SA-104 背景會話管理子命令（agents/attach/logs/stop/kill/rm/respawn）
**開立：** task_pr.py 2026-12-20 01:03:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-104
**分支：** SA-104-swe-20261820
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261820/oh-my-moda
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261820.md
**git log --oneline main..HEAD:**
ea3288c56 WIP: SA-104 釋放 swe 名額給出版阻斷單 SA-008-backport-v0.8.0，本任務回退 Pending

**改了哪些檔與原因：**
SA-104 背景會話管理子命令（ommd agents / attach / logs / stop / kill / rm / respawn），對標 claude，REQ-104 / AC-104-01～06。程式碼位於 crates/oh-my-moda-cli/src/commands/background/（mod.rs, store.rs, list.rs, agents.rs, attach.rs, logs.rs, stop.rs, kill.rs, rm.rs, respawn.rs）與頂層 commands/agents.rs、attach.rs、logs.rs、stop.rs、kill.rs、rm.rs、respawn.rs，測試位於 tests/agents.rs、sa104_background_flow.rs、session.rs。

**驗收條件：**
AC-104-01～06 均已通過：cargo check --workspace --tests Finished；tests/agents.rs 8 / sa104_background_flow.rs 5 / session.rs 7 全數通過。
