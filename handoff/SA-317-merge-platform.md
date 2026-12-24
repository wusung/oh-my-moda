**Task ID:** SA-317
**PR:** #798 https://github.com/wusung/oh-my-moda/pull/798
**分支：** SA-317-swe-20262362
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-20262362
**Head：** ca1382178398a8fbb5bdf1870eca408ea59e1246
**標題：** SA-317: managed 的 sandbox 逐鍵合併並鎖定專案層的放寬
**開立：** task_pr.py 2026-12-24 22:19:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-317：managed 的 `sandbox` 逐鍵合併，並鎖定專案層的放寬（FR-073-09）；含 D-239 各層 `disallowedTools` 聯集。

**Commit**
- `96eaabbd4` SA-317：逐鍵合併、鎖定、L1 端到端
- `e326f3f79` D-239：disallowedTools 聯集、L7 端到端
- `ca1382178` merge main

**驗證（實跑）**
- `cargo check --workspace --tests` 通過；`module_lint` OK。
- 缺陷情境先在未修正程式上失敗（L1 三例、L7 三例），對照組通過；修正後通過。
- 合併後全工作區測試：4509 通過、1 失敗（`d163_prompt_spinner` 的 tmux 環境偶發，單獨重跑 7/7）。

**未完成（詳見交接單 Reply）**
- L1 AC-073-48 僅 e2e 三情境；其餘子項只有單元測試。
- L2 AC-073-09（未信任資料夾）未做 e2e。
- L7 互動模式未做。
- 相對路徑解析、`allowAllUnixSockets` 等未實作。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
