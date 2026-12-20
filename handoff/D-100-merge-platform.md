**Task ID:** D-100
**PR:** #542 https://github.com/wusung/oh-my-moda/pull/542
**分支：** D-100-swe-20262085
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-100-swe-20262085
**Head：** 99d08af7392f994dae0c68112cda5bf3d47580f8
**標題：** D-100: 修正 managed settings 一般純量在 file 層存在時不生效
**開立：** task_pr.py 2026-12-21 03:51:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-100
分支：D-100-swe-20262085
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-100-swe-20262085

本次修正與原因：
PR #542（head bff47c488）CI lint 失敗（run 50669820088，job=lint），合入 main 前擋下。module_lint 兩項違規皆為 bff47c488 新增 `layer_merge::overlay_managed` 命令行造成的 `+1` 越基準（settings.rs 1372 > 基準 1371；merge_and_validate 121 > 基準 120），屬實作缺陷。行為修正本身正確，本輪只消除 lint 回歸，只修本任務的問題，不擴展需求範圍。

修正內容：
- oh-my-moda/crates/oh-my-moda-config/src/settings.rs：以 layer_merge::opt_managed_or_file 取代 tools/allowed_tools/disallowed_tools 三組重複 if-let；語義不變（managed 優先、managed None＝明確未設、兩者皆無則 None），settings.rs 1372->1353，merge_and_validate 121->102。
- oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge.rs：新增 opt_managed_or_file 輔助函式。
- scripts/module-baseline.json：同一個 commit 下修基準（1371->1353，120->102）並一併提交，符合只能下修的棘輪規則。
- docs/notes/swe/D-100.md：補交 2026-12-21 swe-20262089 修正筆記（結果／根因／教訓）。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-100-swe-20262085 log --oneline main..HEAD：
99d08af73 D-100: 修正 lint 回歸，壓回 bff47c488 成長的 settings.rs 與 merge_and_validate 行數
bff47c488 D-100: 修正 managed settings 一般純量在 file 層存在時不生效

驗收條件：
- managed 設 model、使用者層也設 model -> 取 managed（overlay_managed 已就緒，行為不變）
- managed 未設的鍵仍取 file 層
- cargo check --workspace --tests：通過（exit 0，僅預先存在 dead-code 警告）
- cargo test --workspace --no-fail-fast：oh-my-moda-config 345 測試全通過；其餘失敗為預先存在（auth source resolution、permission checking loop、auth_status，與本次修正無關）
- module_lint：MODULE-LINT OK 481

**已合入：** PR #542 cf3fed496947ed6ae7eed086fae078316dc8e0c4（pr_merge.py）
