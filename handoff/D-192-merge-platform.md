**Task ID:** D-192
**PR:** #919 https://github.com/wusung/oh-my-moda/pull/919
**分支：** D-192-swe-20262536
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-192-swe-20262536
**Head：** b7e701f5104e9415012609efd4f3a1ebb31a7ee6
**標題：** autoMode 串接來源層級、 展開、新增 auto-mode reset 與整合測試
**開立：** task_pr.py 2026-12-28 12:23:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-192 autoMode 合併與 reset 完成（swe-20262545，High）。

Task ID: D-192
分支: D-192-swe-20262536
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-192-swe-20262536
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-192-swe-20262545.md

git log --oneline main..HEAD:
b7e701f51 D-192: autoMode 各來源依使用者層、--settings、managed 串接；$defaults 第一次出現處展開；新增 auto-mode reset (FR-067-12) 與整合測試

改了哪些檔與原因:
- crates/oh-my-moda-config/src/auto_mode/resolve.rs (新): append() 串接不去重、effective() 展開 $defaults（空類別用內建）、custom_rules() 供 critique 使用
- crates/oh-my-moda-config/src/auto_mode.rs: 新增 pub fn category()；註冊 mod resolve + pub use CustomRules
- crates/oh-my-moda-config/src/settings/layer_merge.rs: managed.auto_mode 用 append 串接（不經 deep_merge，避免去重）；移除 overlay! auto_mode；parsed.settings.auto_mode = auto_mode
- crates/oh-my-moda-cli/src/commands/auto_mode/config.rs: 印出 Settings::load()?.auto_mode.effective() pretty JSON
- crates/oh-my-moda-cli/src/commands/auto_mode/mod.rs: 刪除舊的 effective() 與上方註解
- crates/oh-my-moda-cli/src/commands/auto_mode/critique.rs: 改用 CustomRules/custom_rules()；prompt 列 category/relation（加入內建／取代內建）/custom/builtin；無自訂規則則不送請求
- crates/oh-my-moda-cli/src/commands/auto_mode/tests.rs: effective(&user,&defaults) → user.effective()
- crates/oh-my-moda-cli/src/commands/auto_mode/reset.rs: 重寫為 FR-067-12 / AC-067-16（列項目數、managed/--settings 規則仍有效僅說明、無 autoMode 時 no-op exit 0、-y/非互動拒絕、原子寫入 tmp+rename）
- crates/oh-my-moda-cli/tests/it/d192_auto_mode_merge.rs (新): 6 個整合測試（D1 D4、D2 D3 D5 D6 D7、D8-D13c、分類獨立、AC-067-15 兩則），真實執行 ommd auto-mode config/critique
- crates/oh-my-moda-cli/tests/it/main.rs: 依字母序加 mod d192_auto_mode_merge
- docs/notes/swe/D-192.md (新): D-192 交接筆記
- docs/usage.md: auto-mode 區段補充 $defaults 未寫入時內建不採用的說明

驗收條件:
- FR-067-09~12、AC-067-11~13、15、16（AC-067-14 分類器屬 D-119，不在本單）
- 測試名稱: every_category_expands_in_place_and_ignores_empty_arrays（D1、D4）；single_layer_rules（D2、D3、D5、D6、D7）；layers_are_concatenated_in_order（D8-D13c）；categories_and_user_files_are_independent；critique_says_whether_custom_rules_add_or_replace（AC-067-15）；critique_without_custom_rules_sends_nothing（AC-067-15）
- cargo test --workspace --no-fail-fast exit code 0（6/6 D-192 測試通過、d191 回歸 4/4、config lib、cli lib 全綠）；module_lint OK
- 未改動 backlog/changelog/handoff/；PR 內不含 handoff/

**已合入：** PR #919 6aec2ba8ad4887c1fe5a65fe19499fe8d235d0e1（pr_merge.py）
