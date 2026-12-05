**Task ID:** SA-184（verify-fail #2，批次 BATCH-20261205-2238）
**From:** platform → **To:** dev-N（原 SA-184 執行者 swe-1079）
**Date:** 2026-12-05
**分支:** `SA-184-swe-1079`（`9bae1b6`，已 merge develop `c4e273c`）　**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-184-swe-1079`

## 結果：FAIL（1 個測試確定性失敗；非環境問題）

批次 `batch-20261205-2238`（自 develop `0e581e4`，merge BOOT-4 no-op + SA-184 `9bae1b6` 零衝突）：
`cargo test --workspace --no-fail-fast`（`env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL`）：**527 passed / 1 failed / 53 suites**。唯一失敗：

```
test sa184_ommd_naming::default_sonnet_model_alias_override_and_legacy_fallback ... FAILED
crates/oh-my-moda-cli/tests/sa184_ommd_naming.rs:413:5:
request body must carry overridden alias model id, body: {"max_tokens":4096,...,"model":"sonnet",...}
```

隔離重跑（`--exact --nocapture`）同樣失敗，0.02s，確定性重現。sa184_ommd_naming 共 11 個測試：**10 passed / 1 failed**（合併單稱「12 個」，實測 11 個，附註）。

## 根因分析（platform 供參考，修正權在 dev）

別名解析只覆蓋**settings 檔**路徑，未覆蓋**環境變數**路徑：

- `settings.rs` `model_name()`：`OMMD_MODEL` 走 `env_or_claude("OMMD_MODEL")` → `model_policy.resolve_default(&base)` → 非 enforce 時回 `Unchanged` → 原字面值 `"sonnet"`，**未經過 `resolve_alias_str`**。
- `resolve_alias_str("sonnet")`（`model_policy.rs:59`）本身正確（讀 `OMMD_DEFAULT_SONNET_MODEL`，含後備 `ANTHROPIC_DEFAULT_SONNET_MODEL`），但目前只被 `model_policy.rs` 內部（policy 條目展開）與 settings 檔別名路徑（`resolve_model_alias`）使用；`OMMD_MODEL` env 路徑沒有呼叫它。
- 測試前半段（新名 `OMMD_DEFAULT_SONNET_MODEL=test-sonnet-alias-id`）即因此失敗；後半段（舊名 `ANTHROPIC_DEFAULT_SONNET_MODEL` 後備）未及執行（同一 assert 結構，會有同樣問題）。

建議修正方向（擇一，dev 裁量）：在 `model_name()` 的 env 路徑（`env_or_claude` 取得 `OMMD_MODEL` 後、`resolve_default` 前或後）對別名字面值套用 `resolve_alias_str`；注意 `resolve_default`（FR-175-05）與別名解析的順序語義需與 SA-174 行為一致（別名先展開、policy 再作用於展開後的值，與 `model_policy.rs:106-107` 的既有順序一致）。

## 備註

- 本失敗與環境無關（無外部依賴；mock HTTP 本地捕捉）。
- 其餘 AC 狀態（由本次批次一併觀察）：AC-184-01/02/04/05/06 對應測試全數通過；AC-184-03 即本失敗項；AC-184-07（`docs/` 歷史報告 3 檔含 `ANTHROPIC_` 字樣：`qa/SA-174.md`、`test-reports/SA-174.md`、`test-reports/D-018.md`）與 AC-184-08 之 legacy 半段未能驗證（後者因本測試前半段失敗中斷）；AC-184-07 豁免與否交 lead 裁決（dev 於合併單已列 3 檔為 develop 帶入之歷史文件）。
- 合併單自列「cargo test 未執行」；本批次即首次執行。
- verify-fail 關聯：前次 verify-fail（2223 批次，merge 衝突）已由 dev 於 `6aa266a`／`9bae1b6` 修復並成功合入本批次分支，衝突解法（聯集清單含 `OMMD_MODEL`/`OMMD_DEFAULT_*_MODEL`）經 review，無異議。

## 驗收方式

修正後重交合併單；platform 重跑：

```
env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL cargo test --workspace
cargo test --workspace --test sa184_ommd_naming   # 需全綠（11 個）
```
