**Task ID:** D-384
**PR:** #1193 https://github.com/wusung/oh-my-moda/pull/1193
**分支：** D-384-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-384-swe-20262796
**Head：** 2d42ee422c6ae77615a4e1f0adf7f17a0ae5e54c
**標題：** 互動 plan 模式的 write/edit 改為詢問使用者
**開立：** task_pr.py 2027-01-01 08:34:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-384：互動 plan 模式的 `write`/`edit` 改為詢問使用者（REQ-203 FR-203-01、AC-203-01），PR #1193 CI 修正重推。

行為：
- 互動 session：`write`/`edit` 先詢問使用者；`allow` 規則與 PreToolUse `allow` 仍要詢問；`deny` 規則優先。
- `-p` 與遠端控制：一律拒絕，含受保護路徑；`--permission-prompt-tool` 回 allow 也不寫入。
- 主會話寫自己的計畫檔不詢問，子代理寫主會話計畫檔要詢問。

本次修正（原因）：CI 退回 4 項 d176_exit_plan_interrupt（ctrl_c / esc × menu / feedback）。全螢幕 PTY 將權限詢問渲染為底部選單（❯ 1. Yes / 2. No），測試卻等待文字行「Allow this action? [y/n]:」超時（handoff/D-384-verify-fail.md）。改為同時等文字行與選單出現游標（D-300），再以 Ctrl+D（EOF＝拒絕）回答；本機與 GitHub 均 5 項全過（QUICK PASS run 53062698373）。

分支：D-384-swe-20262796
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-384-swe-20262796
派工單：handoff/D-384-swe-20262836.md

`git log --oneline main..HEAD`：
2d42ee422c D-384: d176 測試改為等待全螢幕 PTY 的核准選單，不再只等文字詢問
6d89887c27 D-384: 讓 d176_exit_plan_interrupt 測試回應 plan mode write 詢問
2ff5d69563 D-384: 文件補寫 -p 與遠端控制 write/edit 一律拒絕
cb6d4b9895 D-384: 修正 d384_ 測試拒絕按鍵參照 d314
6725ba69fc D-384: 互動 plan 模式的 write/edit 改為詢問使用者

驗收條件（D-384-merge-platform.md）：
- `d384_`：12 項通過
- `d313_`：7 項通過
- `d314_`：18 項通過
- `sa203_`：4 項通過
- `oh-my-moda-agent --lib`：1736 項通過
- 本輪 `d176_exit_plan_interrupt`：5 項通過（QUICK PASS）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
