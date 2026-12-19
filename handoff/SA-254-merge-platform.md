**Task ID:** SA-254
**PR:** #394 https://github.com/wusung/oh-my-moda/pull/394
**分支：** SA-254-swe-20261834
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-254-swe-20261834
**Head：** 62b1358ccfb33963958f9cbb809d9335075f7609
**標題：** SA-254 安全與拒絕界線：預設拒絕系統破壞指令，deny 規則於所有權限模式生效
**開立：** task_pr.py 2026-12-19 20:41:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-254
分支：SA-254-swe-20261834（worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-254-swe-20261834）
PR：#394（保持開著，重推後同一張 PR 更新、重新 review）
狀態：修正中（本輪提交後送 review）

本次修正：
- crates/oh-my-moda-agent/src/loop_.rs：安全政策 Deny 訊息移除 {shown}，不再回顯完整 Bash 命令（NFR-248-01：拒絕訊息不得回顯完整命令、金鑰、token、憑證）。
- crates/oh-my-moda-agent/src/loop_/tests.rs：補強 test_permission_checking，斷言拒絕訊息不含完整命令與憑證。
- docs/notes/swe/SA-254.md：補寫 swe-20261842 筆記（結果／根因／教訓）。

原因：head d83539450 的 review agent 仍 FAIL，剩餘缺陷為 permission_gate 對外訊息回顯完整 Bash 命令（SA-254-verify-fail.md「重驗」段落）。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-254-swe-20261834 log --oneline main..HEAD：
62b1358cc SA-254: 安全拒絕訊息不得回顯完整命令（NFR-248-01）
d83539450 SA-254: 修正 safety_refusal 三邏輯缺陷（sudo rm、--preserve-root、mkfs.ext4）
75cba4bcd SA-254: 安全與拒絕界線（REQ-248）：預設拒絕系統破壞指令，deny 規則於所有權限模式生效

驗收條件：FR-248-01／AC-248-01 系統破壞指令預設拒絕並解釋安全顧慮；FR-248-03 deny 規則於所有權限模式（含 BypassPermissions）生效，置於 decide() 與 mode 評估之前的 hard boundary；NFR-248-02 cargo test --workspace 全綠；NFR-248-01 拒絕訊息不洩漏完整命令、金鑰、token、憑證。

範圍外不實作：驗收檔未註明屬其他任務／阻塞於其他 REQ 的條件（純實作缺陷修正）。

本地驗證：cargo check --workspace --tests 通過（僅既有警告）；cargo test --workspace --no-fail-fast 全綠，0 failed。
