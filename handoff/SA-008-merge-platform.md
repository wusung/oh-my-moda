**Task ID:** SA-008
**PR:** #289 https://github.com/wusung/oh-my-moda/pull/289
**分支：** SA-008-swe-20261649
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-008-swe-20261649
**Head：** 54541f3598f20515bbe8d65acfe11066e4270e57
**標題：** Redo SA-008：AC-008-04 阻塞於 REQ-010 --resume 未部署，無程式缺陷
**開立：** task_pr.py 2026-12-18 00:20:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-008
**分支:** SA-008-swe-20261649
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-008-swe-20261649
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-008-swe-20261649.md
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-008-swe-20261649 log --oneline main..HEAD:**
54541f359 SA-008: Redo 記錄 AC-008-04 阻塞於 REQ-010 未部署，無 SA-008 程式缺陷

**退回原因對應修正:**
- AC-008-04（唯一不符，原文：`--resume <id>` 續接後提問 marker：模型仍能回答 fixture marker）：無 SA-008 程式修正。Acceptance 裁定非 SA-008 程式缺陷，阻塞於 REQ-010（`--resume`/`--continue` 旗標，SA-010）未部署；等價 `--session-id` 重載路徑注入已驗證正常。待 SA-010 部署後重跑 AC-008-04 即可結案，無需重新實作 SA-008。

**驗收條件:**
- AC-008-01 / 02 / 03 / 05 / 06 / 07：PASS（見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-008.md）
- AC-008-04：❌ 阻塞於 REQ-010 未部署（非本任務缺陷）

**本地驗證:** cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 僅 d018_input_echo 3/4 失敗（需模型端點／互動 pty 的環境問題，與 SA-008 無關，main 上已存在）

**筆記:** docs/notes/swe/SA-008.md（與修正同一個 commit 54541f359）
