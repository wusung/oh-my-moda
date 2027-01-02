**Task ID:** D-415
**PR:** #1244 https://github.com/wusung/oh-my-moda/pull/1244
**分支：** D-415-swe-20263104
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-415-swe-20263104
**Head：** a681b059cfdd244fec81e4b4bc73039cfee18d73
**標題：** D-415: availableModels 限制代理檔與環境變數路徑
**開立：** task_pr.py 2027-01-02 19:15:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

D-415 task PR #1244 CI FAIL（run 53281621261，job=lint）的修正重推。CI lint 檢出 `merge_and_validate` 為 109 行，超過單一函式 100 行上限（AGENTS.md「程式碼結構：模組化」），導致 PR 檢查不通過而擋下合入 main。

## 修正原因

在 `oh-my-moda/crates/oh-my-moda-config/src/settings/merge.rs` 將 REQ-175 policy 四鍵裁決（deniedModels／availableModelsMatch／enforceAvailableModels／availableModels）拆分為獨立輔助函式 `model_policy_decision`，使 `merge_and_validate` 縮減至 ≤100 行。

行為不變（D-168 與 D-415 邏輯維持）：
- managed 層存在但未設 enforce（視為 false）→ file 層 `availableModels` 不限制（僅受 deniedModels），送出預設模型不被攔截；
- managed 層 `availableModels` 由 managed 直接裁決，不受此限制（D-415 allowlist 不受影響）；
- file 層 `availableModels` 在 enforce=true 時仍限制。

筆記與修正同一個 commit 寫入 `docs/notes/swe/D-415.md`（`## 2027-01-02 swe-20263133` 節，記錄退回項目、根因、教訓）。

## 分支／worktree（沿用，不另開）

分支：D-415-swe-20263104
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-415-swe-20263104

## 本次提交（main..HEAD）

a681b059cf D-415: 將 merge_and_validate policy 四鍵裁決拆分為 model_policy_decision，修正 CI lint FAIL（job=lint，merge_and_validate 109 行＞100 上限）
738f510127 D-415: file 層 availableModels 在 enforce=false 時不限制（修正 D-168 被允許清單誤攔截）
4e28521ed0 D-415: 文件補上 availableModels 允許清單封鎖說明
cb4e95cad0 D-415: availableModels 允許清單送出前把關

## 驗收條件（D-415-merge-platform.md）

- cli/tests/it/d415_model_allowlist.rs（d415_ 前綴、依字母序登記 tests/it/main.rs），每條路徑「清單外 0 請求」與「只差一個條件的清單內有請求」對照；隔離 HOME、本機 stub、假金鑰；不寫真實 /etc。
- 本機：8 條 d415_ 全過、d411_model_gate 13 條全過（無回歸）；module_lint.py OK。
- GitHub Runner：quick_test test oh-my-moda-cli d415_ → 8 passed；quick_test test oh-my-moda-cli d168_ → 3 passed（D-168 失敗項已過）；quick_test test oh-my-moda-config --lib → 1374 passed。（本輪已全部綠燈）

只修本任務的問題；未碰其他任務。

不合併、不移除 worktree、不直接執行 gh、不 prompt platform。
