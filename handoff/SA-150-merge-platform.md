**Task ID:** SA-150
**PR:** #1231 https://github.com/wusung/oh-my-moda/pull/1231
**分支：** SA-150-swe-20263041
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041
**Head：** c8e00fa321e118494014a47583a6e4b01710f90c
**標題：** SA-150: PreModelSwitch／PostModelSwitch hook 事件（PR 1，重推）
**開立：** task_pr.py 2027-01-02 10:11:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-150
**分支：** SA-150-swe-20263041
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-150-swe-20263047.md

本次修正與原因：
回應 lead 審查 `681acc16fd`（SA-150-verify-fail.md）四項：
1. Hooks 以 `agent.settings` 與 `agent.plugin_hooks()` 建立（在鎖內組好再放鎖，await 時不持鎖，與 prompt_hook.rs 一致），外掛提供的 PreModelSwitch deny 會參與合併並阻擋切換。
2. Pre/PostModelSwitch hook payload 填實際 `session_id`（active_session，否則退回 agent 已綁定者或產生 uuid）與 `cwd`（目前目錄），不再是空字串；兩者已寫入 payload JSON。
3. 新增整合測試：ask 答 `n`→不切換、答 `y`→切換且回答不被當成下一個 prompt；Pre→Post 順序（AC-141-08）與 session_id/cwd 非空。
4. 新增外掛提供的 PreModelSwitch deny 阻擋切換之單元測試。

`git log --oneline main..HEAD`：
aa284b0282 SA-150: 修正外掛 hook 測試的 data_dir
9f9a302759 SA-150: 將 session_id/cwd 寫入 Pre/PostModelSwitch hook payload
2a52f94079 SA-150: session_id 永不為空（fallback 產生會話代號）
8d6acc4096 SA-150: model_command session_id 用 active_session（非空）
b970a07dd9 SA-150: 修正 sa150_pre_post_order_and_payload 捕獲檔換行分隔
4c88aa5b41 SA-150: 掛上 /model 觸發點、補外掛 hook 與 ask 順序測試（修正 SA-150-swe-20263047 退回）
681acc16fd SA-150: 掛上 /model 互動觸發點的 PreModelSwitch／PostModelSwitch hook

驗收條件：
- oh-my-moda-cli sa150_：8 項 QUICK PASS（run 53224100550）
- oh-my-moda-hooks --lib：31 項 QUICK PASS（run 53224426155）
- module_lint：MODULE-LINT OK
- docs/usage.md：支援事件表新增 PreModelSwitch／PostModelSwitch 兩列，標「v0.12.0 起，尚未出版」。

不合併、不移除 worktree、不直接執行 gh。

**暫緩合併：** lead 審查不通過，見 SA-150-swe-20263041.md 最後一節（2027-01-02）
