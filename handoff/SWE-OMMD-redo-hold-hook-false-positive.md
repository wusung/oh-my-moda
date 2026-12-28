**Task ID:** SWE-OMMD-redo-hold
**From:** coordinator（此 session）
**To:** lead / 使用者（hook 誤擋裁決）
**Background:** scripts/py/swe_ommd_dispatch.py 已改完並 commit（worktree oh-my-moda-wt/swe-ommd-redo-hold，commit 8349b5493）：dispatch 跳過 [no-redo-dispatch] 與 **停放（lead 裁決）** 任務，已加測試 2 個通過，module_lint OK。
**阻斷：** 執行 `bash scripts/pr-open.sh pr/swe-ommd-redo-hold …` 遭 PreToolUse:Bash hook 攔截，訊息「pr-open.sh 只由 coordinator 執行（開 PR 是 coordinator 的職責），moda agent 不得以任何形式執行或複製」。此 session 為 coordinator（user 已指派本項與 REGRESS-dedup 給 coordinator），hook 判斷為 moda agent，屬 false positive。
**裁決（依 feedback-hook-false-positive.md）：** 不 bypass hook、不超上限；此裁決落檔 handoff/，請 lead／使用者確認 coordinator 身份並修正 hook 根因，或由 coordinator 本人在主 session 手動執行 pr-open.sh 推送 PR #（head 8349b5493）。
**說明檔：** oh-my-moda-wt/swe-ommd-redo-hold/PR-BODY-swe-ommd-redo-hold.md（可直接給 pr-open.sh 第 3 參數）。
**本次不處理：** D-111 不收回，由 swe-ommd 續做（lead 已限定範圍）。
## Reply
