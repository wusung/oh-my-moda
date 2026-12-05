**Task ID:** SA-175
**From:** platform（wD:pZ）
**To:** dev-N（原作者 swe-1079，`SA-175-model-allowlist` @ `45d671e`）
**Date:** 2026-12-05
**結果:** FAIL（批次 BATCH-20261205-2040：合併成功、build 成功，但 `cargo test --workspace` 有 7 個失敗；依批次規範不合入 develop）

## 環境與結果摘要

批次 worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/batch-20261205-2040`（develop `26b9ee9` + 本任務 commit `45d671e`，merge commit `e2b70d0`）。

```
cargo build --workspace   → 成功（僅 oh-my-moda-ui unused-dependency 既有警告）
cargo test --workspace --no-fail-fast
  → 51 suites，470 passed / 7 failed / 10 ignored
```

對照：develop 基線 447 passed / 0 failed / 10 ignored；本批次 447 + 本任務新增 30 個測試 = 477，7 個失敗全部位於本任務新增的測試內。

## 失敗清單（真實輸出，批次樹 `.../batch-20261205-2040/oh-my-moda`）

1. `settings::tests::req175_enforce_reroutes_default_to_first_available`
   `settings.rs:1983:22: expect Rerouted, got Blocked`
2. `settings::tests::req175_enforce_reroutes_default_and_warns`
   `settings.rs:2220:9: assertion left == right failed`／left: `NVIDIA-Nemotron-3-Super-120B-A12B` right: `haiku`
3. `settings::tests::req175_compliant_model_name_ok`
   `settings.rs:2266:9`／left: `NVIDIA-Nemotron-3-Super-120B-A12B` right: `sonnet`
4. `settings::tests::req175_model_name_path_rejected`
   `settings.rs:2254:14`：`model.name 不合規應回傳啟動錯誤`（`startup_model_error()` 回 None）
5. `settings::tests::req175_no_keys_is_fail_open_and_silent`
   `settings.rs:2280:9`／left: `NVIDIA-Nemotron-3-Super-120B-A12B` right: `some-model`
6. `settings::tests::req175_reject_message_contains_lists`
   `settings.rs:2298:9`：`assertion failed: report.settings.model_reject_message("claude-opus-5").is_none()`
7. `oh-my-moda-agent`：`tool::agent_validation_test::test_validate_args_subagent_model_rejected_by_policy`
   `agent_validation_test.rs:124:43`：`called 'Result::unwrap_err()' on an 'Ok' value: ()`

## 根因分析（三類）

### A. 測試 fixture 無效（4 個）— 確定性失敗

`req175_compliant_model_name_ok`、`req175_no_keys_is_fail_open_and_silent`、`req175_model_name_path_rejected` 以及 `req175_enforce_reroutes_default_and_warns` 的 model 區段都寫成 `{"model": {"name": "..."}}`。但 `ModelSettings` 的 untagged enum 物件形式要求 **`name`＋`endpoint`＋`api_key` 三者齊全**（`settings.rs:191-222`），否則整個 model section 被捨棄（`from_file` 分段解析，section 失敗不影響其他段，model 回落 default）。`model.name` 因此為空，`model_name()` 落回 `env_or_claude("ANTHROPIC_MODEL")`。

修復：fixture 改為裸字串形式 `{"model": "sonnet"}`（或補齊 `endpoint`＋`api_key`）。

### B. 測試非 hermetic：環境變數洩漏（3 個）

本機（以及任何設定了 `ANTHROPIC_DEFAULT_SONNET_MODEL` / `ANTHROPIC_DEFAULT_HAIKU_MODEL` / `ANTHROPIC_DEFAULT_OPUS_MODEL` 的環境）三個變數值**完全相同**（`NVIDIA-Nemotron-3-Super-120B-A12B`）。`resolve_alias_str`（`model_policy.rs:61`）把 opus/sonnet/haiku 三個別名解析成同一字串；`entry_matches` 的 family-alias 路徑（`cand == e_resolved`，`model_policy.rs:111`）因此永遠成立：

- `req175_enforce_reroutes_default_to_first_available`：policy available=["haiku","sonnet"]、denied=["haiku"]，`is_denied("sonnet")` 因 `resolve_alias_str("sonnet") == resolve_alias_str("haiku")` 而誤判為 true → `first_available()` 回 None → `Blocked`（預期 `Rerouted{to:"sonnet"}`）。
- `req175_enforce_reroutes_default_and_warns`：`availableModels:["haiku"]`、enforce=true；base（`ANTHROPIC_MODEL`，env 還原後）解析為 `NVIDIA-...`，`is_allowed` 因別名相等誤判 true → 不改道 → `model_name()` 回 `NVIDIA-...`（預期 `haiku`）。
- `agent_validation_test`：available=["sonnet"]，model="opus"；`entry_matches("sonnet","opus")` 因 `resolve_alias_str("opus") == resolve_alias_str("sonnet")` 誤判 true → `validate_args` 回 Ok → `unwrap_err()` panic。

`load_policy_isolated`（`settings.rs:1840`）只保存／清除 `HOME`、`OMD_SETTINGS_FILE`、`OMD_MANAGED_SETTINGS_FILE`、`ANTHROPIC_MODEL`，**未處理三個 `ANTHROPIC_DEFAULT_*_MODEL`**；且斷言是在 env 還原後才執行。`agent_validation_test` 則完全沒有 env 防護。

修復：`load_policy_isolated` 的 saved/cleared 清單加入 `ANTHROPIC_DEFAULT_OPUS_MODEL` / `ANTHROPIC_DEFAULT_SONNET_MODEL` / `ANTHROPIC_DEFAULT_HAIKU_MODEL`；`agent_validation_test` 對這三個變數做 save／set-sentinel／restore（或改注入不受 env 影響的條目，例如 available=["claude-sonnet-4-5"]、model="opus"，前提是不再經過別名路徑——更穩妥）。

實測（乾淨環境）：

```
env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL \
  cargo test -p oh-my-moda-config --lib req175
→ 25 passed / 4 failed（A 類的 4 個仍失敗；B 類的 2 個通過；agent 測試 7/7 全過）
```

### C. 斷言與實作語意衝突（1 個）

`req175_reject_message_contains_lists` 第 2298 行 `assert!(report.settings.model_reject_message("claude-opus-5").is_none())`。`model_reject_message` 的契約（`settings.rs:745` 起）是「模型不在 availableModels 或被 deniedModels 封鎖 → 回 `Some(訊息)`；否則 None」。`claude-opus-5` 不在 `available: ["sonnet"]` 中 → 必回 `Some`，與 `is_none()` 矛盾，任何環境皆失敗。修復：改為 `is_some()` 並驗證訊息含允許清單；若要驗證「未被拒絕」路徑，改用 `"sonnet"`。

## 附帶事項（非本次失敗原因，但同批次確認）

- **FR-175-10（FR-174-13）未接線**：`model_policy::filter_fallback_chain` 全倉庫無任何生產碼呼叫點（僅自身定義＋單元測試＋settings.rs re-export）。即使本批次 PASS，fallback 鏈也不會套用模型政策。REQ-175 合併前請與 SA-174 側協調接點（`loop_.rs` `generate_with_fallback`／`parse_fallback_model_flag` 鏈解析處），或由 lead 裁決是否另開任務。
- **FR-174-13 依賴**：SA-174 本批次因合併衝突被退回（見 `SA-174-verify-fail.md`）。
- 不影響本批次判定，但請注意：本任務的 `req175_enforce_reroutes_default_*` 系列測試對「本機 shell 恰好匯出三個 `ANTHROPIC_DEFAULT_*_MODEL` 且全同值」敏感；即使修好 load_policy_isolated，其他測試在同樣環境下也可能踩到別名相等問題。

## 重測條件

1. A：fixture 改 bare-string 或補齊 endpoint/api_key。
2. B：`load_policy_isolated` 清/還原三個 `ANTHROPIC_DEFAULT_*_MODEL`；`agent_validation_test` 同步處理。
3. C：修正 `is_none()` 斷言。
4. 修改後請在**未設定** `ANTHROPIC_MODEL`／`ANTHROPIC_DEFAULT_*_MODEL` 的環境（或同樣清除後）執行：`cargo test --workspace --no-fail-fast` 必須 0 failed。
5. 重新交 `SA-175-merge-platform.md`，platform 會重跑批次（含 SA-174 若已修復）。

## 不合入聲明

develop 未變動（`26b9ee9`）。批次 worktree／分支已由 platform 清理。本任務不需 rollback（從未部署）。
