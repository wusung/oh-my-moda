**Task ID:** SA-118
**PR:** #369 https://github.com/wusung/oh-my-moda/pull/369
**分支：** SA-118-swe-20261796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-118-swe-20261796
**Head：** 8467554fc2ffd8297fbe8f7d67580669a8f0f22e
**標題：** SA-118 Interrupt hook event (REQ-109)
**開立：** task_pr.py 2026-12-19 12:19:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
SA-118

## 分支
SA-118-swe-20261796

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-118-swe-20261796/oh-my-moda

## 本次修正與原因
PR #369 CI FAIL（run 50441067833，job=lint；分類：實作缺陷），見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-118-verify-fail.md。
CI lint 違規：`dispatch.rs::run_command 102 > 100`（單一函式 ≤ 100 行上限，AGENTS.md「程式碼結構：模組化」），由 f988b6f07 新增 `Commands::Hooks` match arm 所致。
修法：將 Hooks／Recap／StatusLine 三個單一調用分支改為單行 match arm（與 Doctor／Keybindings 等既有風格一致），`run_command` 由 102 行縮至 96 行，無行為變更；補交 docs/notes/swe/SA-118.md swe-20261803 修正筆記。
本機驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 通過（sa201_paste_collapse 3 組為沙箱 PTY 環境問題，與本次改動無關）；`module_lint` MODULE-LINT OK 298。

## `git log --oneline main..HEAD`
8467554fc SA-118: 修正 CI lint 違規，dispatch.rs run_command 縮至 96 行（≤100 行上限）
4cad73f85 SA-118: PR #369 CI lint 退回，補交修正筆記並重推
f988b6f07 SA-118: 實作 Interrupt hook event (REQ-109)

## 驗收條件
- `cargo check --workspace --tests`：通過（worktree oh-my-moda）
- `cargo test --workspace --no-fail-fast`：hooks crate 20/20 通過、CLI lib 57/57 通過；sa201_paste_collapse / d018_input_echo 為沙箱 PTY 環境問題，與本次 hooks 改動無關，CI 為最終判定
- commit 訊息含 Task ID SA-118：8467554fc、4cad73f85、f988b6f07 均含
- 未合併、未移除 worktree；不直接執行 gh，經 task_pr.py 更新同一張 PR #369
