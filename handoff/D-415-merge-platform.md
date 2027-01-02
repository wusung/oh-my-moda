**Task ID:** D-415
**PR:** #1244 https://github.com/wusung/oh-my-moda/pull/1244
**分支：** D-415-swe-20263104
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-415-swe-20263104
**Head：** 738f510127dd2fe21e23b6ad1fa3558b2fbabaa6
**標題：** D-415: availableModels 限制代理檔與環境變數路徑
**開立：** task_pr.py 2027-01-02 17:59:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

D-415 task PR #1244 CI FAIL（run 53273402240）的修正重推。修正 `availableModels` 允許清單把關與 D-168 managed 層行為的衝突：managed 層存在但未設 `enforceAvailableModels`（視為 false）時，file 層同時設了 `availableModels` 與 `enforceAvailableModels`，file 的 enforce 被 ignored，連帶 file 的 `availableModels` 也不限制（僅受 deniedModels），否則預設模型會被 allowlist 誤攔截而不送出。

## 修正原因

CI NEWFAIL `d168_managed_enforce::d168_managed_other_key_ignores_file_enforce_sends_default`（run 53273402240，base=53265915155）。managed `{"cleanupPeriodDays":30}`（有鍵無 enforce）→ enforce=false，但 file `availableModels:["haiku"]` 仍攔截預設模型 `moda`，導致 0 個請求；期望送出 1 個請求（模型 `moda`）。

root cause：`model_policy.is_allowed` 在 `available` 為 `Some(list)` 時必須命中清單，不論 `enforce`。修正在 `merge_and_validate` 中依來源與 `enforce` 裁決：file 層 `availableModels` 僅在 file 未設 `enforceAvailableModels`（或 managed enforce=true）時生效；managed 層沒 enforce（視為 false）時 file `availableModels` 不限制；managed 層 `availableModels` 由 managed 直接裁決（D-415 的 allowlist 不受影響）。

## 分支／worktree（沿用，不另開）

分支：D-415-swe-20263104
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-415-swe-20263104

## 本次提交（main..HEAD）

738f510127 D-415: file 層 availableModels 在 enforce=false 時不限制（修正 D-168 被允許清單誤攔截）
4e28521ed0 D-415: 文件補上 availableModels 允許清單封鎖說明
cb4e95cad0 D-415: availableModels 允許清單送出前把關

## 驗收條件（D-415-merge-platform.md）

- cli/tests/it/d415_model_allowlist.rs（d415_ 前綴、依字母序登記 tests/it/main.rs），每條路徑「清單外 0 請求」與「只差一個條件的清單內有請求」對照；隔離 HOME、本機 stub、假金鑰；不寫真實 /etc。
- 本機：8 條 d415_ 全過、d411_model_gate 13 條全過（無回歸）；module_lint.py OK。
- GitHub Runner：quick_test test oh-my-moda-cli d415_ → 8 passed；quick_test test oh-my-moda-cli d168_ → 3 passed（D-168 失敗項已過）；quick_test test oh-my-moda-config --lib → 1374 passed。

只修本任務的問題；未碰其他任務。

不合併、不移除 worktree、不直接執行 gh、不 prompt platform。
