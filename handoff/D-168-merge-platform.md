**Task ID:** D-168
**PR:** #1089 https://github.com/wusung/oh-my-moda/pull/1089
**分支：** D-168-swe-20262764
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-20262764
**Head：** 81104b367e521798d756f2f5a145e1618b1808b7
**標題：** D-168: managed 層存在但未設 enforceAvailableModels 時視為 false，忽略 file 層（AC-175-16）
**開立：** task_pr.py 2026-12-31 17:14:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-168
分支: D-168-swe-20262764
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-20262764
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-168-swe-20262764.md

## git log --oneline main..HEAD
81104b367 Merge branch 'main' into D-168-swe-20262764
76d7233a8 D-168: 文件與筆記（不開 PR，停下等 lead 審查）
c7b54fb5c D-168: 端到端測試以 OMMD_MODEL=moda、stub 只送一條（定義 Run 於使用前）
10adbdf90 D-168: 端到端測試以 OMMD_MODEL=moda、不設子代理（第 4 例改）
062d9faad D-168: 端到端測試 managed 存在但未設 enforceAvailableModels 時回退 file 層（不設 OMMD_Model）
2781dabfc D-168: 單元測試只計「已忽略」警告並補改道斷言（僅改測試）
74eeadc45 D-168: 依 lead 審查修正 resolve_enforce 參數與警告分支
36e33a142 D-168: managed 存在但未設 enforceAvailableModels 時回退 file 層（AC-175-16）

## 改了哪些檔與原因

D-168 本任務（managed 層存在但未設 enforceAvailableModels 時視為 false，忽略 file 層；AC-175-16 / FR-175-02）：
- crates/oh-my-moda-config/src/settings/policy_layers.rs：PolicyRaw 加 has_keys 欄位；take_policy_keys 填 !obj.is_empty()；新增 managed_enforce(layer)（has_keys 為 false 回 None，否則等同 layer_ref 的 enforce 引用）；resolve_enforce 內部以 managed.is_some() 判定 managed_present；警告分兩種：managed 有出現該鍵（含型別錯誤）→「已由 managed settings 設定，已忽略」，否則→「managed settings 存在但未設 enforceAvailableModels，視為 false；已忽略 {src} 的設定」
- crates/oh-my-moda-config/src/settings/merge.rs：resolve_enforce 第一個引數改為 managed_enforce(managed.as_ref())，merge_and_validate 行數與 main 相同
- crates/oh-my-moda-config/src/settings/tests.rs：load_policy_isolated 可見度改為 pub(super)，供 policy_layers/tests.rs 使用，不複製
- crates/oh-my-moda-config/src/settings/policy_layers/tests.rs（新）：6 項 d168_* 單元測試（managed 有其他鍵、managed {}、managed 不存在、managed 有設 enforce、managed 只設 enforce 清單在 file 層、managed 型別錯誤 enforce），每例核對 enforce 值與警告確切條數
- crates/oh-my-moda-cli/tests/it/d168_managed_enforce.rs（新）：3 項端到端測試（參考 d166_subagent_model.rs；file 層 {"availableModels":["haiku"],"enforceAvailableModels":true}，OMMD_MODEL=moda、不帶 --model；managed {"cleanupPeriodDays":30} → 送出 moda、恰一條忽略警告；managed {} / 無 managed 檔 → 送出 haiku、無忽略警告），斷言 stub 收到的請求 model
- crates/oh-my-moda-cli/tests/it/main.rs：依字母序登記 mod d168_managed_enforce
- docs/usage.md：「availableModels/availableModelsMatch/deniedModels 模型閘門」一節補上 enforceAvailableModels 行為表，標「v0.12.0 起，尚未出版」
- docs/notes/swe/D-168.md（新）：做法、測試結果、commit 紀錄

branch 合併 main（81104b367）帶進來的非 D-168 變更：
- docs/qa/D-331.md、docs/test-reports/D-331.md、handoff/D-331-merge-platform.md、handoff/PR-1082-done-platform.md：刪除（D-331 PR #1082 已合入 main 的清理）
- docs/requirements/backlog.md：D-331 行更新（PR #1082 已修正舊測試並重推）

## 驗收條件
- FR-175-02：managed 層存在（設定檔載入且含 ≥1 頂層鍵）時僅讀 managed；managed 不存在或為 {} 時讀 file 層
- AC-175-16：managed 存在但未設 enforce → 視為 false，file 層也有設時恰一條「managed settings 存在但未設 enforceAvailableModels，視為 false；已忽略 {src} 的設定」警告；managed 有設 enforce → managed 勝出（沿用舊文字）；managed {} / 不存在 → 讀 file，無忽略警告
- OQ-9：availableModels 合併規則不變（managed 只設 enforce、清單在 file 層時仍以 file 的清單改道）
- 每項皆有測試證據：單元測試 6 項 d168_* 通過（quick_test.py test oh-my-moda-config --lib d168_ → 6 passed）、端到端測試 3 項 d168_ 通過（quick_test.py test oh-my-moda-cli d168_ → 3 passed）、module_lint → MODULE-LINT OK 1612
