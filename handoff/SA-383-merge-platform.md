**Task ID:** SA-383
**PR:** #843 https://github.com/wusung/oh-my-moda/pull/843
**分支：** SA-383-swe-20262454
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-383-swe-20262454
**Head：** ecbd347dbcc671453a666be750a7becb75a4c3ff
**標題：** SA-383: 外掛未支援元件警告
**開立：** task_pr.py 2026-12-26 09:02:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-383
**分支：** SA-383-swe-20262454
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-383-swe-20262454

## 本次修正（PR #843 重驗 FAIL，head 7668a8c3f）
- manifest `outputStyles`（路徑或路徑陣列）宣告的輸出風格未被讀取；`output_styles()` 改為預設 `output-styles/` 與 manifest 宣告路徑的 `.md` 檔聯集（同一檔只計一次），`counts()` 與 `present()` 皆採用（FR-333-01、02）。
- 路徑限制在外掛根目錄內（`collect_md()`），不跟隨符號連結。
- 測試：單元測試 `manifest_declared_output_styles_alone_count_as_present`、`manifest_declared_output_style_array_and_default_dir_are_unioned`；整合測試 `ac01_manifest_output_style_only_plugin_installs_with_warning`（退回的輸入 B）。
- 筆記：`docs/notes/swe/SA-383.md` 追加 `## 2026-12-26 swe-20262461`。

## 未做（review 備註，非 FAIL 項目，不在本次範圍）
- manifest `mcpServers` 指向 .mcpb／.dxt：屬 FR-333-03 範圍，另案處理。
- manifest `commands` 陣列內項目為目錄：每目錄計 1，屬計數精度，另案處理。
- 整合測試未涵蓋 `--plugin-dir` 路徑（AC-333-02）：另案補測。
- `plugin.rs` 的 `discover_any` 簽名行寬：由 CI 格式檢查判定，本次未改。

## 提交
`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-383-swe-20262454 log --oneline main..HEAD`：
715136c55 SA-383: 外掛未支援元件警告（原提交）
7668a8c3f SA-383: 輸出風格列入未支援警告；命令物件格式計鍵數（PR #843 review FAIL）
ecbd347db SA-383: manifest outputStyles 計入未支援警告（PR #843 重驗 FAIL）

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：4715 passed、1 failed（`d297_resume_name::resume_name_match_is_exact`，PTY 時序，單獨執行連續 2 次皆 4/4 通過；與本次改動無關）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #843 e343367283d31782612a395092701bd7c5757312（pr_merge.py）
