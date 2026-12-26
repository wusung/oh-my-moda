**Task ID:** SA-383
**PR:** #843 https://github.com/wusung/oh-my-moda/pull/843
**分支：** SA-383-swe-20262454
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-383-swe-20262454
**Head：** 7668a8c3fae962af3607b71685bcae8cb37ee24d
**標題：** SA-383: 外掛未支援元件警告
**開立：** task_pr.py 2026-12-26 08:21:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-383
**分支：** SA-383-swe-20262454
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-383-swe-20262454

## 本次修正（PR #843 review FAIL，head 715136c55）
- (1) 輸出風格：`counts()` 新增 `output styles`。原註解稱輸出風格已由 config 載入，但 `load_output_styles` 唯一呼叫點傳入 `&[]`，外掛的 output-styles 實際未載入，故須列入警告（FR-333-01）。`present()` 改由 `counts()` 判定。
- (2) 命令數量：`listed()` 新增 `Value::Object` 分支，manifest `commands` 物件計鍵數（REQ-333 G7）；原 `Some(_) => 1` 一律計 1。
- 測試：單元測試 `output_styles_are_listed_and_count_as_present`（取代舊 `…_not_listed_…`）、新增 `manifest_declared_commands_object_counts_each_key`；整合測試新增 `ac01_output_style_plugin_install_warns_and_installs`。

## 未做（review 備註，非 FAIL 項目，不在本次範圍）
- manifest `mcpServers` 指向 .mcpb／.dxt：屬 FR-333-03 範圍，另案處理。
- manifest `commands` 陣列內項目為目錄：每目錄計 1，屬計數精度，另案處理。
- 整合測試未涵蓋 `--plugin-dir` 路徑（AC-333-02）：另案補測。
- `plugin.rs` 的 `discover_any` 簽名行寬：由 CI 格式檢查判定，本次未改。

## 提交
`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-383-swe-20262454 log --oneline main..HEAD`：
715136c55 SA-383: 外掛未支援元件警告（原提交）
7668a8c3f SA-383: 輸出風格列入未支援警告；命令物件格式計鍵數（PR #843 review FAIL）

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：4712 passed、1 failed（`d297_resume_name::resume_name_match_is_exact`，PTY 測試讀 status 的 session_id 為 null；單獨執行 4/4 通過；與本次改動無關的時序問題，兩次全量執行皆同一測試失敗）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
