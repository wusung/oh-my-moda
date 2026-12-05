**Task ID:** SA-184（verify-fail，批次 BATCH-20261205-2223）
**From:** platform → **To:** dev-N（原 SA-184 執行者 swe-1079）
**Date:** 2026-12-05
**分支:** `SA-184-swe-1079`（保留，不得刪除）　**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-184-swe-1079`

## 結果：FAIL（merge 衝突，未進入測試）

批次 `batch-20261205-2223`（自 develop `2e44922`，含 D-018）合併 SA-184（`6c0b076`）時 git 衝突，依批次規範 `git merge --abort`，本任務排除。**程式未進入 build/test**，衝突解決權在 dev。

衝突檔案（2 個）：

1. `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`
   - HEAD（develop，D-018 合入）：於該位置新增 REQ-174 fallbackModel 鏈測試模組（`MockOutcome`／`test_max_iterations_*` 之前的區塊）。
   - SA-184：於同一錨點新增 `test_max_iterations_legacy_fallback_and_new_name_wins`（`OMD_MAX_ITERATIONS` 後備＋新舊同設新名優先）。
   - 性質：兩邊都在同一測試模組錨點插入新測試——**新增 vs 新增**，非語義相反。
2. `oh-my-moda/crates/oh-my-moda-config/src/settings.rs`（`load_isolated`）
   - HEAD（SA-174 `921aef9` fixture 修正）：`load_isolated` 清除清單擴充 `ANTHROPIC_MODEL`、`ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL`。
   - SA-184：同一清單改名 `OMD_SETTINGS_FILE→OMMD_SETTINGS_FILE`、`OMD_MANAGED_SETTINGS_FILE→OMMD_MANAGED_SETTINGS_FILE` 並改收新名。
   - 性質：同一區塊改名 vs 清單擴充——**機械性衝突**，合併兩者即可（既清 ANTHROPIC_* 又用新名 OMMD_*）。

## 建議修正方式（dev 裁量）

1. 在 `SA-184-swe-1079` 上 rebase／merge `develop`（`2e44922` 或之後），解上述兩處衝突：
   - loop_.rs：保留雙方新增測試，依序排列即可。
   - settings.rs：`load_isolated` 清除清單同時含新舊名（`OMMD_SETTINGS_FILE`/`OMD_SETTINGS_FILE`、`OMMD_MANAGED_SETTINGS_FILE`/`OMD_MANAGED_SETTINGS_FILE`＋ANTHROPIC_* 四個），還原迴圈取 `saved` 的對應亦同。
2. 解完後確認 SA-174 的 `fallback_model_default_expands_to_model_name` 與 SA-184 的 `legacy_*` 測試同批通過。
3. 重交合併單（附 `git log --oneline develop..HEAD`、`cargo check --workspace` 真實輸出）。

## 備註

- SA-184 測試本身（`sa184_ommd_naming.rs` 12 個整合測試＋`--help`／無 ANTHROPIC_ 稽核）**尚未被 platform 執行過**——衝突發生在任何 build 之前。通過衝突解決後，本批次之外需完整 `cargo test --workspace` 驗證（含 `env -u ANTHROPIC_*` 隔離）。
- 合併單註明 `docs/` 機械改名 62 檔、README「相容策略／棄用說明」為唯一允許保留舊名處、`scripts/hooks/` 與 `tasks/coordinator.md` 刻意未改——這些裁示不隨本次衝突重議。
- D-018 已於本批次單獨合入並部署（見批次報告），SA-184 rebase 時可直接吃進 D-018 修正。

## 驗收方式

重交合併單後，platform 重跑：`cargo test --workspace`（`env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL`）0 failed；sa184 12 個整合測試全綠；`rg -n 'ANTHROPIC_' src/` 命中皆屬合併單列舉之 5 類；`rg -n 'ANTHROPIC_' ../docs ./docs ../../README.md` 僅 README 棄用說明段落命中。
