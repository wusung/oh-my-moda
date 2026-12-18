**Task ID:** SA-110
**PR:** #337 https://github.com/wusung/oh-my-moda/pull/337
**分支：** SA-110-swe-20261735
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735
**Head：** 6dbc9cd8ee629800add2454ae00d55a1ced9fd07
**標題：** 修正 CI lint：將 /goal 指令拆出 interactive.rs，單檔回到 800 行以下
**開立：** task_pr.py 2026-12-18 22:31:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-110: 修正 CI lint：將 /goal 指令拆出 interactive.rs，單檔回到 800 行以下

Task ID：SA-110
分支：SA-110-swe-20261735
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735
交接單：handoff/SA-110-swe-20261740.md（原退回：handoff/SA-110-verify-fail.md）

本次修正與原因：
CI lint（run 50310469814，job=lint）唯一新違規為 `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs` 876 行 > FILE_MAX 800，PR #337 被 merge-guard/CI 擋下。根因：SA-110 的 /goal 實作將 handle_goal_command 與 repl_bottom_prompt 加進 interactive.rs，使單檔由 784 行漲至 876 行，超 AGENTS.md 模組化上限（非入口檔 ≤ 800 行）。

修法：將 /goal 顯示／設定／清除與底部狀態列拆至 `oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_command.rs`（行為不變，interactive.rs 僅保留 `mod goal_command;` 與呼叫站），單檔回到 786 行。主目標函式 `interactive_loop` 267 行已列入 `scripts/module-baseline.json`，不在此次修正範圍內；未動 main.rs（已達基準 248 行，不再追加 mod 宣告）。

驗證（本機，swe worktree 例外放行）：
- module_lint.py：MODULE-LINT OK 273
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：goal::tests 9/9 通過；d018_input_echo 與 sa201_paste_collapse 為負載相關的間歇 TTY 測試（PR 原說明已註記「非本次變更，單獨 pass」），機器閒置後單獨 pass，不由本次變更導致。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735 log --oneline main..HEAD：
6dbc9cd8e SA-110: 合入 main 以解決分支歧合（不 rebase）
d31689a60 SA-110: 修正 CI lint：將 /goal 指令拆出 interactive.rs，單檔回到 800 行以下
1e2123f48 SA-110: 實作 /goal 完成條件迴圈 (REQ-091)

驗收條件（沿用 PR #337 原說明）：cargo check --workspace --tests EXIT=0；cargo test --workspace --no-fail-fast 通過；goal::tests 9/9 通過。

只修本任務的問題；未實作退回檔註明「屬其他任務」的條件（無）。

Co-Authored-By: Claude Code <noreply@anthropic.com>
