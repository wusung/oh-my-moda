**Task ID:** D-060
**PR:** #540 https://github.com/wusung/oh-my-moda/pull/540
**分支：** D-060-swe-20262062
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0
**Head：** 00f4fcdcabeb122dbe4b74b8ea3f94e22a1443e1
**標題：** D-060: backport v0.8.0-rc.16 cherry-pick 904d240 (擋出版)
**開立：** task_pr.py 2026-12-21 02:43:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-060 backport v0.8.0 已完成

Cherry-pick commit 904d240601a1518ab29e0932e8f3d8503bcf537d 到 release/v0.8.0 已成功（分支 D-060-backport-v0.8.0，現重名 D-060-swe-20262062）。

commit：00f4fcdca（Merge pull request #514 from wusung/D-060-swe-20262003）
工作樹：clean

後續由 triage 執行 `backport-register.sh --seal D-060-backport-v0.8.0`，release.sh 下一輪合併。
