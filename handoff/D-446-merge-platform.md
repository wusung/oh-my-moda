**Task ID:** D-446
**PR:** #1210 https://github.com/wusung/oh-my-moda/pull/1210
**分支：** D-446-swe-20262905
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-446-swe-20262905
**Head：** 9b8d0f7b0a2acace11ad9499ee82115e463b0216
**標題：** --dangerously-skip-permissions 生效
**開立：** task_pr.py 2027-01-01 14:00:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-446 --dangerously-skip-permissions 生效

見交接單 D-446-swe-20262905.md Reply 區。

實作：--dangerously-skip-permissions 等同 --permission-mode bypassPermissions，走 apply_gate 路徑；測試 d446_skip_permissions.rs（4 项）。

**暫緩合併：** 缺派工單要求的「旗標＋deny 規則仍擋下」測試，補上並通過後移除本行（lead 2027-01-01）
