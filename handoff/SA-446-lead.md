**Task ID:** SA-446
**From:** lead（triage 擬稿）　**To:** sa（先寫 REQ），之後 swe-<n>
**優先度：** Low
**狀態：暫不可派：規格未定**（沒有 REQ）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-446-swe-<n>`（`<wt>`，分支 `SA-446-swe-<n>`，從 main 建）

# `ommd plugin list --json`

## 依據與現況

- 來源：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-144-lead.md` 定案。REQ-063 FR-063-02 已寫「支援機器可解析輸出（如 `--json`）」。
- 未實作：`args/plugin.rs`（約 42）`List` 只有 `verbose`；未見分支或 commit。
- 部分實測（CC 2.1.357，`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-083/cc-2.1.357/local.txt` 約 39 行起）：輸出為陣列；本機市集外掛有 `id`（`名@市集`）、`version`、`scope`、`enabled`、`installPath`、`installedAt`、`lastUpdated`、`readFromFolder`、`folderVersion`、`mcpServers` 等；也列 `@builtin`。

## sa 要補（REQ 與實測）

非市集來源（路徑、git、`--plugin-dir`）的 `id`／`scope`／`installPath`；停用項目；相依帶入的欄位名；`--verbose` 併用；`--available` 是否納入；registry 損壞與壞 manifest 的行為；壞欄位提示（SA-148）是否入 JSON。

## pm 要定

是否列內建項目、`requiredByOrganization`（REQ-125 前例不納入）；「相依帶入標示」需 SA-144 的 `auto_installed`，是否分兩批。

## 插入點（根 `<wt>/oh-my-moda/crates/oh-my-moda-cli/src`）

- `args/plugin.rs`（約 42）：加 `json`。
- `commands/plugin/list.rs`（約 6）：JSON 分支，資料來自 `state.rs` `InstalledPlugin`。
- `commands/plugin/mod.rs`（約 85）：`list` 目前在 `build_plugin_agent` 之後，會註冊並連 MCP。建議比照 `Update` 提前返回並保留 `pluginRedirects` 套用（lead 定）。

## 規則（暫定，以 REQ 為準）

- stdout 只有一份合法 JSON；無外掛為 `[]`；警告走 stderr；不加 `--json` 輸出不變。
- registry 損壞：現行 `unwrap_or_default` 顯示「沒有外掛」且 exit 0；`--json` 建議非零結束。

## 安全

- 不輸出 `options`。`mcpServers` 不得含 `env`、headers 與展開後的值。
- `source` 若為含帳密 URL 須遮罩。
- manifest 字串不可信；`serde_json` 不跳脫 DEL 與 C1 控制字元，輸出到終端前須處理。

## 重疊與行數

SA-083（`args`、`mod.rs`）、SA-144（`list.rs`、`state.rs`）、SA-384（`state.rs`）、D-366。`list.rs` 26、`mod.rs` 131、`args/plugin.rs` 約 165，皆不在 module-baseline。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/sa446_plugin_list_json.rs`（依字母序登記）。

| `sa446_` 負向 | 對照（只改一項） |
|---|---|
| 無外掛：`[]`、不含文字訊息 | 一個外掛：一筆 |
| 不加 `--json`：原文字 | 加 `--json` |
| 停用：`enabled:false` | 啟用：`true` |
| `options` 放假秘密：輸出不含 | 同紀錄的 `name` 有輸出 |
| `source` 帶假帳密：不含 | 無帳密 URL 保留 |
| registry 損壞：依裁決 | 正常：exit 0 |
| 不帶起 MCP（若採提前返回） | 標記腳本直接執行會留標記 |

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-446:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa446_`（項數大於 0），另跑 `sa148_`。隔離 HOME、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 文件：`<wt>/docs/usage.md`、`<wt>/docs/notes/swe/SA-446.md`。結果寫在 `## Reply` 之後（`###` 標題），通知 lead。

## Reply
