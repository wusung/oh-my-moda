**Task ID:** D-444
**PR:** #1222 https://github.com/wusung/oh-my-moda/pull/1222
**分支：** D-444-swe-20263014
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-444-swe-20263014
**Head：** ab305c565c7bd1b769c0199404336e53bdf33b1e
**標題：** D-444: plan 模式 -p 寫一般檔案並帶 --permission-prompt-tool 時交核准工具
**開立：** task_pr.py 2027-01-02 01:56:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-444
分支: D-444-swe-20263014
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-444-swe-20263014
交接單: /home/ubuntu/Workspace/oh-my-moda-wt/D-444-swe-20263014/handoff/D-444-lead.md

git log --oneline main..HEAD:
ab305c565c D-444: plan 模式 -p 寫一般檔案並帶 --permission-prompt-tool 時交核准工具

改動檔與原因：
- docs/notes/swe/D-444.md：新增開發筆記（16 行）。
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/plan_gate.rs：plan_write 新增 target 參數；`-p`（headless）+ prompts=User + --permission-prompt-tool + 非遠端 + 非受保護路徑 → PlanWrite::Ask，交 ask_prompt_tool；不帶工具、受保護路徑（.git/hooks 等）、遠端控制（local_approver）維持拒絕（D-384）。
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_permission.rs：呼叫端傳入 target。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d444_plan_prompt_tool_write.rs：新增 D-444 整合測試，已依字母序登記 tests/it/main.rs。9 項：一般檔 allow/deny/無工具、allow 規則不過略核准工具、受保護路徑不叫核准工具、edit、--permission-prompts none 維持拒絕、--allowed-tools Write 仍詢問、PreToolUse allow 仍詢問。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d384_plan_write_asks.rs：-p 一般檔案改為交核准工具（D-444 取代，註明非永久規格）；受保護路徑仍拒絕。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：登記 d444_plan_prompt_tool_write 模組（依字母序）。

驗收條件：
- module_lint.py → MODULE-LINT OK。
- quick_test.py test oh-my-moda-cli d444_ → 9 passed, 0 failed（QUICK PASS run 53174085209）。
- 本機 cargo check/test：未執行（交接單禁止；cargo-limit/cargo_gate 阻止本機編譯，CI 為最終判定）。

本單不純文件、不純設定、crates 淨為淨增加（非超過 150 行的淨刪除），故不加純文件/純設定/大量刪除標記。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #1222 908b720ca36d0b3fa931f311fec49eb6463adfd5（pr_merge.py）
