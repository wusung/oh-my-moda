**Task ID:** D-132
**PR:** #1072 https://github.com/wusung/oh-my-moda/pull/1072
**分支：** D-132-swe-20262747
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-132-swe-20262747
**Head：** 9fb4d2bcb77ef2ce2e60c920aefcf8598dbd1334
**標題：** 未設定模型錯誤訊息改為 Claude Code 寫法，物件 endpoint/api_key 可省略
**開立：** task_pr.py 2026-12-31 12:45:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-132
**分支:** D-132-swe-20262747
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-132-swe-20262747
**派工單:** handoff/D-132-swe-20262747.md

## 改動摘要

未設定模型時的錯誤訊息建議使用 `settings model.name`，但 `{"model": {"name": "x"}}`（缺 `endpoint`、`api_key`）會被當成無法解析，照做會失敗；寫成 `{"model": "x"}` 則正常。

依 PM 裁決修正三處：

1. `crates/oh-my-moda-cli/src/setup/model_unset.rs:12`：`HINT` 從 `"Set a model with OMMD_MODEL, settings model.name, or --model."` 改為 `"Set a model with OMMD_MODEL, settings \"model\": \"<模型名稱>\", or --model."`（Claude Code 寫法）。
2. `crates/oh-my-moda-model/src/moda.rs:173`：錯誤訊息從 `"no model configured: set OMMD_MODEL, settings model.name, or --model"` 改為 `"no model configured: set OMMD_MODEL, settings \"model\": \"<模型名稱>\", or --model"`。
3. `crates/oh-my-moda-config/src/settings/model_settings.rs`：`ModelRepr::Object` 的 `endpoint`/`api_key` 加 `#[serde(default)]`，可省略，預設空字串（即用預設端點／從環境變數讀金鑰）。更新相關文件註解。

## 測試

- `crates/oh-my-moda-config/src/settings/model_settings/tests.rs`：新增四個測試，驗證物件只有 `name` 時可解析且 `endpoint`/`api_key` 預設為空：
  - `object_with_only_name_parses_and_defaults_endpoint_api_key`
  - `object_with_name_and_empty_endpoint_parses`
  - `object_with_name_and_empty_api_key_parses`
  - `object_with_name_endpoint_api_key_all_present`

## 驗收結果

- `module_lint.py`：OK，無新違規
- `quick_test.py check oh-my-moda-config`：PASS local cad7bc448＋未 commit 改動
- `quick_test.py check oh-my-moda-model`：PASS local cad7bc448＋未 commit 改動
- `quick_test.py test oh-my-moda-config --lib model_settings`：QUICK PASS，5 passed，0 failed（https://github.com/wusung/oh-my-moda/actions/runs/52903099193）

**驗收條件逐項：**
1. ✅ 兩處提示改為 `\"model\": \"<模型名稱>\"`（model_unset.rs + moda.rs）
2. ✅ 物件形式的 `endpoint`、`api_key` 改為可省略（`#[serde(default)]`，預設空字串）
3. ✅ 補測試：只有 `name` 的物件可解析且模型生效（5 測試通過）

TASKPR OPEN

**已合入：** PR #1072 1deb10578d884b5c744cecb73b83ee7f102dc0d4（pr_merge.py）
