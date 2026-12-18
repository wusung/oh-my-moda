**Task ID:** SA-107
**PR:** #329 https://github.com/wusung/oh-my-moda/pull/329
**分支：** SA-107-swe-20261719
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-107-swe-20261719
**Head：** 033d47d8b740d52baea314c6aa66a32134dc04c2
**標題：** 實作自動壓縮視窗 (/autocompact)
**開立：** task_pr.py 2026-12-18 19:38:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-107
分支: SA-107-swe-20261719
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-107-swe-20261719/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-107-swe-20261719.md

`git log --oneline main..HEAD`:
033d47d8b feat(SA-107): implement /autocompact automatic context compression

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/autocompact.rs（新）：autocompact 核心模組（REQ-107 / REQ-009），解析 settings.context.autocompact（tokens:<N>、純數字、auto、disabled），依閾值壓縮歷史並保留最近區段。
- crates/oh-my-moda-agent/src/autocompact/tests.rs（新）：14 個單元測試（解析、token 計數、壓縮、閾值行為）。
- crates/oh-my-moda-agent/src/lib.rs：登記 `pub mod autocompact;`（字母序）。
- crates/oh-my-moda-cli/src/args.rs：新增 `--autocompact <THRESHOLD>` 選項。
- crates/oh-my-moda-cli/src/setup.rs：`load_settings` 新增 autocompact 參數，CLI 覆寫 settings.context.autocompact。
- crates/oh-my-moda-cli/src/app.rs、interactive.rs、commands/{agent_prompt,default,forward_subagent,plugin/{configure,install,mod,prune,restore_set_aside,tag,update},session,subagent}/*.rs：所有 load_settings 呼叫點傳入 autocompact。
- crates/oh-my-moda-agent/src/loop_.rs：run 與 run_streaming 在建立訊息前呼叫 apply_autocompact 壓縮歷史。

調回 module_lint 基準（CI lint job=lint）：loop_.rs／args.rs 行數、loop_.rs::run/run_streaming 與 agent_prompt.rs::run 函式行數，MODULE-LINT OK 257。

驗收條件：
- cargo check --workspace --tests：通過，無 error。
- cargo test --workspace --no-fail-fast：0 失敗（含 autocompact 14 測試）。
- scripts/py/module_lint.py：MODULE-LINT OK 257。

本次僅實作 SA-107 自動壓縮視窗，不觸碰其他任務範圍。

**已合入：** PR #329 a17deb08f33355b36f6f2dd7b045ab9bfdad54d0（pr_merge.py）
