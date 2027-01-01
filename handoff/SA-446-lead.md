**Task ID:** SA-446
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Low
**狀態：可派**（規格已定）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-446-swe-<n>`（`<wt>`，分支 `SA-446-swe-<n>`，從 main 建）

# `ommd plugin list --json`

## 依據

- REQ-063 FR-063-02（PM 2027-01-01）與末節「CC 2.1.358 實測：`plugin list --json`」。
- lead 定案：registry 損壞時非零結束；`list --json` 比照 `update` 提前返回、不啟動 MCP。
- 不在本單：`--available`、`--data-size`（第二批）；內建項目、`requiredByOrganization`、相依帶入標示（不做）。
- 形狀參考：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-083/cc-2.1.357/local.txt`（約 39 行起）。

## 做法（根 `<wt>/oh-my-moda/crates/oh-my-moda-cli/src`）

1. `args/plugin.rs` `List`（約 45）加 `json`。
2. 新檔 `commands/plugin/list/json.rs`（或同層 `list_json.rs`）組輸出。
3. `commands/plugin/mod.rs`：在 `pluginRedirects` 套用之後、`build_plugin_agent` 之前（`Update` 那一段旁）處理 `List { json: true }` 並返回。文字模式不動。

## 欄位（只輸出 ommd 有資料者）

| 項目 | 輸出 |
|---|---|
| 一般 | `id`（目前為 `name`；SA-083 合入後 `名@市集`）、`version`、`scope`（`user`）、`enabled`、`installPath`（`path`）、`installedAt`（`installed_at`） |
| `--plugin-dir` | `id: <名>@inline`、`scope: session` |
| `--plugin-dir` 路徑不存在 | `id: inline[0]`、`enabled: false`、`errors`、`errorDetails`，exit 0 |
| 停用 | `enabled: false`，仍列出 |
| 壞欄位（SA-148） | `notes`、`noteDetails: [{type: "manifest-field-ignored", plugin}]`（沿用 `ignored_fields`） |
| 安裝後 manifest 壞掉 | 該項 `errors`、`errorDetails[type=manifest-parse-error]`；其他照列、exit 0 |
| 來源資料夾消失 | 該項 `errors`（`Plugin directory not found…`），exit 0 |
| 無外掛（含 registry 檔不存在） | `[]` |
| registry 損壞 | stderr 錯誤、非零結束、stdout 無輸出、檔案不改寫（與 CC 刻意不同） |

`lastUpdated`、`projectEnabled` 等 ommd 沒有資料的欄位省略，不填假值。`mcpServers`：有資料才輸出，移除 `env`、headers，不展開變數。

## 安全

- 不輸出 `options`、`env`、headers；任何含帳密網址遮罩。`source` 不是 CC 欄位，不輸出。
- manifest 字串不可信：`serde_json` 不跳脫 DEL 與 C1 控制字元，輸出時改為 `\u00XX`（JSON 仍合法、資料不變）。
- stdout 只有一份 JSON；警告一律走 stderr。

## 重疊與行數

SA-083（`args`、`mod.rs`）、SA-144（`state.rs`）、SA-384（`state.rs`）、D-366（合入前確認導向行為）。`list.rs` 26、`mod.rs` 131、`args/plugin.rs` 約 165，皆不在 module-baseline。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/sa446_plugin_list_json.rs`（依字母序登記），隔離 HOME、假金鑰。

| `sa446_` 案例 | 對照（只改一項） |
|---|---|
| 無外掛：`[]`、不含文字訊息 | 一個外掛：一筆且欄位正確 |
| 不加 `--json`：原文字輸出 | 加 `--json` |
| 停用：`enabled:false` | 啟用：`true` |
| `options` 放假秘密：輸出不含 | 同紀錄 `id` 有輸出 |
| `source` 帶假帳密、`mcpServers.env` 帶假值：不含 | 同紀錄 `installPath` 有輸出 |
| registry 損壞：非零、stdout 空、檔案位元組不變 | 正常 registry：exit 0 |
| 不啟動 MCP（標記腳本未留下標記） | 同設定跑文字 `list`：有標記（現行行為） |
| 壞 manifest／目錄消失：該項有 `errors`、其他照列 | manifest 正常：無 `errors` |
| `--plugin-dir` 有效：`@inline`／`session` | 路徑不存在：`inline[0]` |
| 名稱含 DEL／C1：原始位元組不出現、解析後值相同 | 一般名稱 |

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-446:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa446_`（項數大於 0），另跑 `sa148_`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 文件：`<wt>/docs/usage.md`、`<wt>/docs/notes/swe/SA-446.md`。結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認

- `--json` 與 ommd 既有的 `--verbose` 併用：CC 沒有 `--verbose`、exit 1。本單取併用即拒絕（clap `conflicts_with`）。
- `mcpServers.args` 可能含秘密：本單照輸出 `command`／`args`（與設定檔同為使用者層資料）；要更嚴就省略 `args`。

## Reply

### Lead 定案（2027-01-01）

- `--json` 與 `--verbose` 併用：拒絕（`conflicts_with`），採本單做法。
- `mcpServers`：輸出 `command` 與 `args`，與設定檔原文相同、不展開變數；`args` 內帶帳密的網址同樣遮罩。使用說明寫明：`args` 若直接寫了金鑰會出現在輸出中，金鑰應放在 `env`。測試加一列：`args` 含帶假帳密的網址 → 不出現；對照：無帳密的網址原樣保留。
- 優先度 Low，排在 High、Medium 之後派工。

### lead 稽核（2027-01-01）

未派。裁決已定，Low，排隊中。
