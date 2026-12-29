**Task ID:** D-119
**PR:** #956 https://github.com/wusung/oh-my-moda/pull/956
**分支：** D-119-swe-20262578
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-20262578
**Head：** 41de5ea38778f013801455fb9bf745eaea009622
**標題：** D-119: auto mode 分類器參考最近對話與 autoMode 規則
**開立：** task_pr.py 2026-12-29 12:39:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-119
分支: D-119-swe-20262578
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-20262578/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-119-swe-20262578.md
PR: 更新 PR #956（lead 裁決：PR #956 完整 CI 失敗 2 項）

git log --oneline main..HEAD:
41de5ea38 D-119: d044 規則測試改為斷言使用者與 --settings 規則達分類器，專案規則維持不外洩
2cb66f83b D-119: docs/usage.md D-119 節移至 repo 根目錄並標註 v0.12.0
47a6d5b9e D-119 segment 2 follow-up: secret test with control + usage.md v0.12.0 heading
759f8e8e7 D-119 segment 2: classifier prompt escapes <, redact tests, d119 integration tests
94557f8c7 D-119: 修正 module_lint、3 個測試、句點與 tempdir（segment 1 收尾）
772378a63 D-119: 修正 prompt 換行/引號、截斷方向、redact 還原與分類器專用函式
58e27d2fb Merge branch 'main' into D-119-swe-20262578
3d85eee36 D-119: auto mode 分類器 prompt 加入近期對話脈絡與 autoMode 規則；稽核行只走 debug sink
299d9161f D-119: auto mode 分類器 prompt 加入近期對話脈絡與 autoMode 規則；稽核行只走 debug sink

改了哪些檔與原因：
- crates/oh-my-moda-cli/tests/it/d044_project_rules.rs（只改測試檔，不改產品碼）：
  - user_settings_does_not_leak_auto_mode_rules_untrusted → 改名為 user_settings_rules_reach_classifier_untrusted，並改為斷言四個 autoMode 標記（environment/allow/soft_deny/hard_deny）**全都出現**於分類器請求中（使用者設定與 --settings 是有效來源，與資料夾是否受信任無關，REQ-067 FR-067-07）。
  - custom_settings_does_not_leak_auto_mode_rules_untrusted → 改名為 custom_settings_rules_reach_classifier_untrusted，同樣斷言四個標記全都出現。
  - project_settings_does_not_leak_auto_mode_rules_untrusted / _trusted：斷言維持不變，不放寬，作為對照組（專案規則不得外洩）。
  - 模組說明與 MARKERS 註解更新，移除「撤回 PR #901」的過期說明。

驗收條件：
- module_lint OK 1196（baseline 未調高），工作樹乾淨。
- GitHub quick_test oh-my-moda-cli d044_：4 passed，run 52449469084。
- GitHub quick_test oh-my-moda-cli d119_：5 passed，run 52449811576。

TASKPR OPEN
