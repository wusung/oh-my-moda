**Task ID:** D-334
**PR:** #1046 https://github.com/wusung/oh-my-moda/pull/1046
**分支：** D-334-work-time
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/work-time-timestamp
**Head：** fc56dfa0110e41388079dc0c5bfa786175ea8eab
**標題：** work_time.py 支援 D-334 時間戳耗時算法
**開立：** task_pr.py 2026-12-30 22:43:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-334
**分支:** D-334-work-time
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/work-time-timestamp
**派工單:** handoff/D-334-design-lead.md（流程腳本，由 coordinator 修改）

**純設定：** 是

`git log --oneline main..HEAD`:
fc56dfa01 flow: work_time.py 支援 D-334 時間戳耗時算法（coordinator 流程腳本）

改了哪些檔與原因：
- scripts/py/work_time.py：改用 ommd messages.jsonl 的 timestamp 欄位計算模型與工具耗時（D-334 已部署）；epoch() 支援數字 timestamp（goal 事件）與 ISO 字串；自動偵測是否有 timestamp，有則用相鄰間隔算法，無則用舊算法；新增 ts_method 欄位（timestamp／legacy／mixed），兩種算法結果分開標示；report() 表頭新增「算法」欄。

驗收條件：
- bash -n / python3 -I -m py_compile 語法通過
- collect/report 執行正常，WORK-TIME OK
- 舊紀錄（無 timestamp）仍用 legacy 算法；新紀錄（有 timestamp）用 timestamp 算法；結果分開標示
- goal 事件的 timestamp 是數字，另外處理（跳過間隔計算）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
