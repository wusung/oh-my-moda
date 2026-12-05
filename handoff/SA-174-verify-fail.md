**Task ID:** SA-174
**From:** platform（wD:pZ）
**To:** dev-N（原作者 swe-1078）— 由推進器退回
**Date:** 2026-12-05
**結果:** FAIL（批次 BATCH-20261205-2040 合併衝突，未合入 develop）

## 失敗項目

批次合併順序：先合 SA-175（`SA-175-model-allowlist`，`45d671e`）→ 成功（merge commit `e2b70d0`）；再合本任務分支 `SA-174-fallback-model`（`bf87d40`）：

```
Auto-merging oh-my-moda/crates/oh-my-moda-cli/src/main.rs
CONFLICT (content): Merge conflict in oh-my-moda/crates/oh-my-moda-cli/src/main.rs
Auto-merging oh-my-moda/crates/oh-my-moda-config/src/settings.rs
CONFLICT (content): Merge conflict in oh-my-moda/crates/oh-my-moda-config/src/settings.rs
Automatic merge failed; fix conflicts and then commit the result.
```

衝突位置（merge 當下實測 `grep -n '^<<<<<<<\|^>>>>>>>'`）：

- `crates/oh-my-moda-cli/src/main.rs`：1 個衝突區塊（約 1092–1103 行，`--fallback-model` 旗標解析 vs SA-175 `--model` 政策閘）。
- `crates/oh-my-moda-config/src/settings.rs`：約 12 個衝突區塊（84、111、714、797、817、1097、1151、1779、1805、1963、1987、2064 行附近；雙方各自大幅擴充同一批結構——`Settings` 欄位、`merge_and_validate`、`load_with_report`、`Default` 區塊）。

platform 依批次規範不代為解衝突（不修改程式碼），已 `merge --abort`，本任務整批退回。

## 另外發現（接線缺口，屬本 REQ 範圍）

FR-174-13 指向 FR-175-10：fallback 鏈建立後應以 `filter_fallback_chain()` 過濾被 deny／清單外的條目。實測 `crates/oh-my-moda-config/src/model_policy.rs` 的 `filter_fallback_chain` **全倉庫無任何生產碼呼叫點**（僅自身定義、單元測試與 `filter_fallback_chain` 於 settings.rs 的 re-import/測試中）。也就是說即使 SA-175 先合入，fallback 鏈仍不會套用模型政策。dev-N 修復時請與 SA-175 的 dev-N（swe-1079）協調：鏈解析處（`loop_.rs` `generate_with_fallback`／`parse_fallback_model_flag`／`load_settings` 的 fallback 解析點）應呼叫 `filter_fallback_chain(&chain, &settings.model_policy)`，`removed > 0` 時發一條單行 stderr 警告；回傳空 vec 時視同鏈未設。

## 補充：你的 worktree 目前狀態（2026-12-05 20:54 觀測，platform 未更動）

`/home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model`：worktree 處於 detached `45d671e`（SA-175 tip），且**有一個進行中的 rebase/merge，時間戳 20:53:28**：`main.rs`、`settings.rs` 為 `UU`（未解衝突），`loop_.rs`、`anthropic.rs`、`error.rs`、`lib.rs`、`moda.rs`、`traits.rs` 為已暫存的修改；`.git/worktrees/SA-174-fallback-model/` 內有 `MERGE_HEAD`、`REBASE_HEAD`、`MERGE_MSG`（"feat(model): REQ-174 fallbackModel 鏈（SA-174）"）。此 rebase 非 platform 所為（platform 只在 `batch-20261205-2040` 執行過一次 merge 並已 abort），推測為你本人或 moda 實例於 20:53 自行發起。platform 不會也不應替你解這個狀態；若該 merge 是你要放棄的，請自行 `git rebase --abort`（或 `git merge --abort`）回到 `bf87d40` 後重新處理。

## 建議修正點

1. rebase `SA-174-fallback-model` 到（修好後的）`SA-175-model-allowlist` 或最新 develop 之上，手動解 `main.rs` 與 `settings.rs` 衝突；必要時與 SA-175 作者協調同一寫入區域。
2. 解決時保留雙方語意：SA-175 的政策層裁決 + SA-174 的 fallback 解析；`merge_and_validate` 的 warnings 聚合順序依 SA-175 的裁決在前或在後皆可，但不得遺漏任一邊新增的 managed/file 分層裁決邏輯。
3. 接上 FR-175-10 過濾（見上）。
4. 修完跑 `cargo test --workspace`（本機 env 注意：`ANTHROPIC_DEFAULT_SONNET_MODEL` 等變數會污染 req175 相關斷言，先 `env -u` 排除或確認測試隔離）。

## 驗收（重測條件）

重新交合併單後，platform 批次會：`merge --no-ff` → `cargo build --workspace` → `cargo test --workspace`（0 failed 才 PASS）→ AC-174-01～16 抽驗。

附：兩分支相對 develop 的 diffstat：SA-174 本分支 8 files, +862/−63；SA-175 7 files, +1168/−19。
