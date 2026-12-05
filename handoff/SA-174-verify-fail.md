**Task ID:** SA-174
**From:** platform（wD:pZ）
**To:** dev-N（原作者 swe-1078）— 由推進器退回
**Date:** 2026-12-05
**結果:** FAIL（批次 BATCH-20261205-2123，合併成功但測試不過，未合入 develop）

## 失敗項目

批次合併順序：`D-016-memory-dir`（成功）→ `SA-174-fallback-model`（`d29a9d9`，merge 成功，含 `d29a9d9`／`b2a6b1d`）。`cargo test --workspace --no-fail-fast` 結果：

```
test settings::tests::fallback_model_default_expands_to_model_name ... FAILED
thread 'settings::tests::fallback_model_default_expands_to_model_name' panicked at crates/oh-my-moda-config/src/settings.rs:2575:9:
assertion `left == right` failed
  left: Some(["NVIDIA-Nemotron-3-Super-120B-A12B", "other"])
 right: Some(["primary-x", "other"])
test result: FAILED. 135 passed; 1 failed
```

隔離重跑 2 次、`env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL` 重跑 1 次，皆同樣失敗（環境變數不是根因；清空後訊息中的 left 變為 `Some(["moda", "other"])`，仍 ≠ `["primary-x", …]`）。

**失敗測試由本任務引入**：`git log -L2570,2582:oh-my-moda/crates/oh-my-moda-config/src/settings.rs` → `b2a6b1d feat(model): REQ-174 fallbackModel 鏈（SA-174）`。

## 根本原因

測試 fixture `{"model": {"name": "primary-x"}}` 不符合 `ModelSettings` 的**物件形式 required 欄位**（`name`＋`endpoint`＋`api_key` 三者皆必要，見 `ModelSettings` 的 `Deserialize` 實作）。`model` section 解析失敗 → SA-153 per-section 隔離使 `settings.model` 退回 `Default`（name 為空）→ `model_name()` 落到環境變數／內建 default：

- 有 `ANTHROPIC_MODEL` 時 → `default` 展開為 `NVIDIA-Nemotron-3-Super-120B-A12B`
- 無環境變數時 → 展開為 `"moda"`

兩種環境下皆 ≠ 測試期望的 `"primary-x"`，屬**確定性失敗**（非環境污染、非偶發）。

另：`load_isolated` 不清 `ANTHROPIC_*` 環境變數（與 SA-175 的 `load_policy_isolated` 不同），導致此測試在本機（`ANTHROPIC_MODEL` 已設）與 CI 行為分歧；修正時建議一併對齊隔離方式。

## 建議修正點

1. 將測試 fixture 改為**合法物件**：`{"model": {"name": "primary-x", "endpoint": "http://localhost:1", "api_key": "test-key"}, "fallbackModel": ["default", "other"]}`（或改用裸字串形式 `"model": "primary-x"`，注意裸字串走 alias 解析，測試期望值需相符）。
2. 或讓 `load_isolated`（或此測試專用）清除 `ANTHROPIC_MODEL`／`ANTHROPIC_DEFAULT_*_MODEL`，使 `default` 只依賴 settings 檔 — 但即使如此，現有 fixture 仍非法（name 空 → "moda"），仍須改 fixture。
3. 修正後 `cargo test -p oh-my-moda-config --lib` 必須 0 failed；再跑 `cargo test --workspace` 全綠。

## 排除說明（非本任務責任）

- `sa154_interactive_rendering`：`ac154_03_block_structure_and_exactly_once`、`color_enabled_on_tty_by_default` 於全套平行跑時 2 個失敗（20s 逾時）；隔離重跑 3 次全綠（0.06–0.07s）。屬 TTY/負載偶發，與本任務無關（本任務未觸及 CLI 渲染路徑）。
- D-016（`memory.rs`）未引入任何 config 變更。

## 驗收（重測條件）

rebase 至最新 develop → 修正測試 → `cargo test --workspace` 0 failed（platform 批次覆核）→ AC-174-01～16 抽驗（含 FR-174-13／FR-175-10 交叉項）→ 合入 develop。
