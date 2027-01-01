**Task ID:** SA-371（第 1 批）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，v0.13.0
**前置：D-409、D-411、D-414 全部合入 main 後才能派（目前三者皆未合入）。開工時重核行號。**
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-371-swe-<n>`（`<wt>`，分支 `SA-371-swe-<n>`，從 main 建）

# `availableModels`、`deniedModels` 支援 `<供應商>/*`（REQ-397 FR-397-01～06）

## 前置分支改了什麼（讀碼）

- D-409：改 `resolve_default`、`first_available`（新增 `_with(name_of)` 版本）與 `settings/provider/policy.rs`。triage 原列的 `deniedModels` 裸名繞過由它修，不在本單。
- D-411：新增送出前把關 `model_gate.rs`，判斷走 `is_denied`。
- D-414：改 `settings/merge.rs`、`policy_layers.rs`、`allowed_display`。
- 現行行號（合入後會變）：`config/src/model_policy.rs` `entry_matches` 102、`is_denied` 159、`is_allowed_custom` 183、`first_available` 203、`resolve_default` 212；`settings/merge.rs` 62、76。

## 裁決

1. `<id>/*` 在比對層處理，涵蓋名稱含 `/` 的模型，兩種 match mode 相同。
2. `moda/*` 放行與封鎖全部 moda 模型（裸名也算），**不得**影響 `acme/m1`。
3. `*`、`*/m`、`acme/gpt*`、`acme/sub/*` 不展開，各警告一次（含條目與來源檔）；`deniedModels` 的警告寫明沒有封鎖任何模型。
4. 指名條目收窄只影響該供應商（FR-397-03）。
5. Default 改道跳過 `…/*`；沒有可用的指名條目時啟動失敗並說明；不為展開而查 `/models`。
6. 層級規則不變（`deniedModels` 只讀 managed）。
7. `moda` 的裸名條目（如 `m1`、`opus`）是否算收窄 `moda/*`：REQ 未寫，待 pm。回覆前不實作該收窄，只處理 `moda/<名>`，在 Reply 列出。

## 行數（皆不在 module-baseline）

`model_policy.rs` 260（D-409 約再加 19）、`policy_layers.rs` 232、`merge.rs` 114。`settings/tests.rs` 1363（基準 1364），**不要加測試在這裡**；單元測試放新檔 `model_policy/tests.rs`。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/sa371_provider_wildcard.rs`（依字母序登記），照 AC-397-01～06，每組只改一個條件。另加：

- `moda/*` 不放行 `acme/m1`；`deniedModels: ["moda/*"]` 不擋 `acme/m1`。
- 子代理、分類器等走送出前把關的入口：`deniedModels: ["acme/*"]` 時 stub 收到 0 個請求。
- `/model` 清單與 `--list-models` 依 FR-397-05。

既有測試：搜尋未發現以 `…/*` 為前提的案例。NFR-397-01：沒有自訂供應商時輸出不變，`d166_`、`d168_`、`sa177_`、`sa365_` 須照舊通過。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-371:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa371_`（項數大於 0），另跑上列回歸與 `d409_`、`d411_`。隔離 HOME、127.0.0.1 stub、假金鑰；不寫真實 `/etc`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md` 模型限制段補寫法與收窄規則（標「v0.13.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-371.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 裁決（2027-01-01）：規格採用

等 D-409、D-411、D-414 合入，並排在 D-415 之後（同改 `model_policy.rs`）。裁決 7 待 pm 回覆。

### pm 裁決（2027-01-01，REQ-397 FR-397-03）

moda 的裸名條目（含家族別名）算收窄 `moda/*`。實作與測試以此為準，並加一項對照：清單只有 `moda/*` 時，moda 的模型全部可用。

### lead 稽核（2027-01-01）

未派。等 D-409、D-411、D-414、D-415 合入。
