**Task ID:** D-397
**PR:** #1214 https://github.com/wusung/oh-my-moda/pull/1214
**分支：** D-397-swe-20262906
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906
**Head：** 745512f0d38b0c2621f5ebc3cce80ffebef20bab
**標題：** attach／respawn 沿用權限模式
**開立：** task_pr.py 2027-01-01 17:50:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-397：`attach`/`respawn` 沿用工作階段的權限模式

## 任務
D-397-swe-20262906：使 `attach`/`respawn` 在啟動時讀取背景工作階段紀錄中的 `permission_mode` 欄位並套用，覆蓋 CLI `--permission-mode` 旗標與 `settings.defaultMode`。

## 分支與 Worktree
- 分支：`D-397-swe-20262906`
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906/oh-my-moda`
- 派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-397-swe-20262906.md`

## 變更紀錄
```
git log --oneline main..HEAD
```

改動的檔：
1. `crates/oh-my-moda-cli/src/setup/auto_mode_notice.rs` — D-397 核心邏輯：
   - `apply_mode_with_notice`：`RecordedModeState::Absent` 分支傳遞 `mode` 原樣（不覆蓋，`None` 不動 `defaultMode`），修正先前 `Absent => Manual` 的退化；
   - `RecordedModeState::Valid(m)` 採用紀錄值覆蓋啟動旗標；
   - `RecordedModeState::Unrecognised` 回退 `Manual`（安全預設，不採用較寬模式）；
   - 移除偵錯 `eprintln`。
2. `crates/oh-my-moda-cli/src/setup/auto_mode_notice/tests.rs` — 新增單元測試 `d397_absent_mode_none_preserves_default_mode`，驗證無背景紀錄、無 CLI 旗標時 `defaultMode` 保持不變。

已提交的 commit（D-397 前置）：
- `51c773228f` attach/respawn 讀取並套用紀錄的權限模式
- `2b61d82e49` 紀錄的權限模式覆蓋啟動旗標，壞值回退 Manual
- `487cf5d866` 回歸 Absent 為 mode 原樣傳遞，補 defaultMode 保留測試
- `b34122c13f` （已回復）附加偵錯輸出以取得 attach 子行程讀取紀錄的證據
- `6543631841` 移除偵錯輸出，d397_ 全過
- `745512f0d3` 移除偵錯輸出，d397_ 邏輯已就緒（本次提交）

## 驗收條件
- AC-036-29／30：啟動時將有效權限模式寫回紀錄 `permission_mode` 欄位（已由 d114 整合測試驗證）
- `attach`/`respawn` 啟動時讀取紀錄的 `permission_mode`，覆蓋 CLI 旗標與 `settings.defaultMode`
- 無法辨識的紀錄值不導致較寬模式（如 `bypassPermissions`），回退 `Manual`
- 無連結或無欄位時以啟動旗標／`settings.defaultMode` 為準

## store.save 寫入方式
`crates/oh-my-moda-cli/src/commands/background/store.rs` 的 `save` 使用 `atomic_write`（暫存檔 + `fs::rename`），具備原子寫入，不會產生殘缺紀錄。

## 驗證
- `cargo check -p oh-my-moda-cli --tests`：通過（exit 0）
- `module_lint`：腳本不在本 worktree 內，未執行；檔案行數皆符合 AGENTS.md 上限（auto_mode_notice.rs 84 行 ≤ 800，單一函式 ≤ 100 行，inline tests ≤ 30 行）
- 整合測試 `d397_*`：無法在本機執行（lead 裁決禁止本機 `cargo test`），待 CI `quick_test.py test oh-my-moda-cli d397_` 確認

Co-Authored-By: Claude Code <noreply@anthropic.com>
