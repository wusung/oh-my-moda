**Task ID:** SA-104
**PR:** #411 https://github.com/wusung/oh-my-moda/pull/411
**分支：** SA-104-swe-20261820
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261820
**Head：** 67a1b93c9ef533b623088e8c4d7c81e31746c1f7
**標題：** SA-104 背景會話管理子命令（agents/attach/logs/stop/kill/rm/respawn）
**開立：** task_pr.py 2026-12-20 01:28:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-104
**分支：** SA-104-swe-20261820
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261820/oh-my-moda
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261873.md
**git log --oneline main..HEAD：**
67a1b93c9 SA-104: PR #411 merge-guard FAIL 修正，補標純文件任務並記錄本輪筆記
ea3288c56 WIP: SA-104 釋放 swe 名額給出版阻斷單 SA-008-backport-v0.8.0，本任務回退 Pending

**改了哪些檔與原因：**
本次僅補交接筆記 docs/notes/swe/SA-104.md：2026-12-20 swe-20261873 輪次記錄 SA-104-verify-fail.md 的退回項目、根因與教訓。
程式碼方面：此分支相對 main 已無 crates/ 異動——背景會話子命令 agents/attach/logs/stop/kill/rm/respawn 與測試 agents.rs、sa104_background_flow.rs、session.rs 已於 PR #333 合入 main（`git diff main HEAD --stat -- oh-my-moda/crates/oh-my-moda-cli/src/commands/background/` 為空）；HEAD ea3288c56 為「本任務回退 Pending」的回退 WIP。

**驗收條件：**
- 本機 cargo check --workspace --tests：Finished，無失敗
- 本機 cargo test --workspace --no-fail-fast：全通過（無 test result: FAILED）
- merge-guard：PR 說明標註「**純文件：** 是」，重驗預期通過

**純文件：** 是

**已合入：** PR #411 0291177f4094d4d308e4977392bf9aa85dc2206b（pr_merge.py）
