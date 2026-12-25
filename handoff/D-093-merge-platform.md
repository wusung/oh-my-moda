**Task ID:** D-093
**PR:** #808 https://github.com/wusung/oh-my-moda/pull/808
**分支：** D-093-swe-20262413
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-093-swe-20262413
**Head：** 1ffedb64bc8278bd0b0753b54bb7aa78ca321b28
**標題：** Redo: 純名稱安裝先查已登錄的 marketplace
**開立：** task_pr.py 2026-12-25 02:52:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-093（Redo）
**分支：** D-093-swe-20262413
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-093-swe-20262413
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-093-swe-20262413.md
**Commits：**
```
1ffedb64b D-093: Redo 純名稱安裝先查已登錄的 marketplace，查無則報錯
```

## 退回原因與逐條對應（驗收檔 docs/acceptance/D-093.md）

| # | 驗收條件 | 退回結果 | 本 PR |
|---|---|---|---|
| 1 | 單段名稱不存在 → rc=1、訊息逐字相符、registry 不建立、plugin list 無該名稱 | ✅ 通過 | 不變；整合測試 `pure_name_not_found_in_marketplace_fails_without_writing_registry` 保留 |
| 2 | 已登錄 marketplace 含該名稱 → 找得到（REQ-125 AC-125-05(a)） | ❌ `is_plugin_in_marketplace` 恆回 `false` | 修正：`install/known_marketplace.rs` 讀 `~/.ommd/settings.json` 的 `extraKnownMarketplaces`（`directory`→`<path>/.claude-plugin/marketplace.json`、`file`→`<path>`），比對 `plugins[].name`；讀取或解析失敗視為未找到；不發網路請求 |

根因：驗收檔「不符與疑點」指出的樁碼（`install.rs` 原 `is_plugin_in_marketplace`，`let _ = _name; false`）。已刪除，改由 `known_marketplace` 實作。

## 變更檔
- `crates/oh-my-moda-cli/src/commands/plugin/install.rs`：移除樁碼，登記 `known_marketplace` 模組並引入。
- `crates/oh-my-moda-cli/src/commands/plugin/install/known_marketplace.rs`（新）：查找邏輯，純函式拆分（`local_manifest_paths`、`manifest_lists_plugin`）。
- `crates/oh-my-moda-cli/src/commands/plugin/install/known_marketplace/tests.rs`（新）：單元測試。
- `crates/oh-my-moda-cli/src/commands/plugin/install/tests.rs`：刪除斷言樁碼恆為 false 的舊測試（已由新測試取代）。
- `crates/oh-my-moda-cli/tests/d093_plugin_install_marketplace.rs`：更新說明註解（斷言不變）。
- `crates/oh-my-moda-cli/tests/d093_plugin_install_marketplace_found.rs`（新）：已登錄 directory marketplace 含 `d093pl` → 不報找不到、rc=0。
- `docs/notes/swe/D-093.md`（新）：Redo 筆記。

## 未實作的範圍（逐條說明）
- **REQ-125 AC-125-05(a) 後半「依 REQ-063 由 marketplace 安裝」未實作。** 找得到時的行為與既有純名稱路徑相同：只寫入 registry（source=default），不複製或載入外掛檔案。完整 marketplace 安裝（`marketplace add`／`install` 取檔）屬 REQ-063 的 marketplace 客戶端，未在本次範圍（驗收檔未要求、PM 未指定本任務實作）。rc.1 changelog 須同時寫明：純名稱安裝只支援「查無即報錯」與「已登錄本機 marketplace 找得到即註冊」，不取檔。
- 只支援本機 `directory`／`file` 來源；`git`、`url`、`github` 來源的 marketplace 不查（需網路，本次不發網路請求）。
- 未處理 `OMMD_SETTINGS_FILE` 覆寫路徑：查找只讀使用者層 `~/.ommd/settings.json`，與 QA 的登錄方式一致。
- 未實作 `marketplace add` 子命令（ommd 目前沒有）。

## 測試證據
- `cargo check --workspace --tests`：EXIT=0（`ommd-sandbox/d093-check.log`）
- `cargo test --workspace --no-fail-fast`：TEST_EXIT=0，全部 `test result` 行皆 `0 failed`（`ommd-sandbox/d093-test.log`）；含新增 `known_marketplace::tests::*`（4 項）與 `d093_plugin_install_marketplace_found`（1 項）、`d093_plugin_install_marketplace`（1 項）。
- 驗收檔的條件 #2 以已部署執行檔實測須於 rc 部署後由 qa 重跑（本 PR 未部署）。

**已合入：** PR #808 6bcef2b428e6b9648c995b7ada911bc0c12e9d29（pr_merge.py）
