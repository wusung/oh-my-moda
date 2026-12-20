# REQ-284：`ommd gateway` 選項對標（`--config` YAML、`--check config`）

**狀態：** 不採用（PM 2026-12-20，見 backlog SA-302）——moda 不需要企業 gateway（moda 端點本身即 LiteLLM proxy）；與 REQ-101 一併不採用，不立任務。

## 功能描述
REQ-101 定義的 `gateway` 選項（`--port`、`--host`、`--tls-cert`、`--tls-key`）與 Claude Code 實際介面不符。Claude Code 的 `claude gateway` 只有 `--config <path>`（gateway YAML 設定）與 `--check <checks...>`（執行檢查後結束，不啟動）。依對標原則，REQ-101 與 CC 衝突屬缺口；本 REQ 定義正確介面與 `--check config` 的驗證行為。

## Claude Code 行為（來源）
`claude gateway --help`（本機 Claude Code 2.1.353，2026-12-20 實跑）：

```
Usage: claude gateway [options]

Run the enterprise auth/telemetry gateway

Options:
  --check <checks...>  Run these checks (comma or space-separated) and exit
                       without starting. Available: config
  --config <path>      Path to gateway YAML config
  -h, --help           Display help for command
```

sa 實測 `--check config`（2026-12-20）：
- 設定檔不存在：`claude gateway: ENOENT: no such file or directory, open '<path>'`，exit 1。
- YAML 語法錯：`claude gateway: YAML Parse error: Unexpected token`，exit 1。
- YAML 為 `{}`：輸出 schema 驗證錯誤陣列（JSON），必填頂層鍵 `listen`（object）、`upstreams`（array）、`session`（object）、`store`（object）各一筆 `Required`，exit 1。
- 未知檢查名：`claude gateway: unknown --check bogus. Available: config`，exit 1。

## 使用者故事
作為企業管理員，我想在部署前用 `ommd gateway --check config --config gw.yaml` 驗證設定檔，在 CI 中擋下錯誤設定，而不必真的啟動 gateway。

## 功能需求 (FR)
- FR-284-01：`ommd gateway` 選項對齊 CC：`--config <path>`、`--check <checks...>`、`-h/--help`；移除 REQ-101 的 `--port`／`--host`／`--tls-cert`／`--tls-key`（監聽位址與 TLS 改由 YAML `listen` 區塊設定）。
- FR-284-02：`--check` 接受逗號或空白分隔的檢查名，目前只有 `config`；執行完即結束，不啟動伺服器。全部通過 exit 0，任一失敗 exit 1。
- FR-284-03：`--check config` 依序驗證：檔案可讀 → YAML 可解析 → schema 驗證（必填 `listen`、`upstreams`、`session`、`store`，型別分別為 object／array／object／object）。錯誤訊息以 `ommd gateway: ` 為前綴；schema 錯誤逐筆列出路徑、期望型別與原因。
- FR-284-04：未知檢查名輸出 `ommd gateway: unknown --check <名稱>. Available: config`，exit 1。
- FR-284-05：未加 `--check` 時，以 `--config` 的設定啟動 gateway；設定驗證失敗時不啟動、exit 1（與 `--check config` 同一套驗證）。

## 非功能需求 (NFR)
- NFR-284-01：錯誤訊息不得印出設定檔中的憑證值（如 upstream key、session secret）。
- NFR-284-02：`--check config` 不連網、不綁定 port。
- NFR-284-03：模組化：`cli/src/commands/gateway.rs`＋設定驗證放 library crate；`cargo test --workspace` 全綠。

## 驗收條件（可測試）
- AC-284-01：`ommd gateway --help` 列出 `--check`、`--config`，不列 `--port`／`--host`／`--tls-cert`／`--tls-key`。
- AC-284-02：`ommd gateway --check config --config /不存在.yaml` → 訊息含檔案不存在原因，exit 1。
- AC-284-03：YAML 語法錯的檔案 → 訊息含 YAML 解析錯誤，exit 1。
- AC-284-04：內容為 `{}` 的檔案 → 列出 `listen`、`upstreams`、`session`、`store` 四筆必填錯誤，exit 1。
- AC-284-05：四個必填鍵齊備且型別正確的檔案 → exit 0，且 `ss -ltn` 未出現新監聽 port。
- AC-284-06：`ommd gateway --check bogus --config ok.yaml` → `unknown --check bogus. Available: config`，exit 1。
- AC-284-07：設定檔含 upstream key 且 schema 錯誤時，錯誤輸出不含該 key 值。

## 相依
- REQ-101（gateway 子命令；本 REQ 取代其 FR-101-01 選項定義與 AC-101-01／02）。

## 建議里程碑
M3：與 REQ-101 同批。

## 優先序與規模
P3／S（介面與設定驗證；gateway 伺服器本體仍屬 REQ-101）。

## 依賴關係圖（Mermaid）
```mermaid
graph LR
  REQ-101[REQ-101 gateway] --> REQ-284[REQ-284 gateway config 與 check]
```

## 開放問題（待裁決）
- OQ-1（已裁決，PM 2026-12-20）：moda 不需要企業 gateway；本 REQ 與 REQ-101 一併不採用。
- OQ-2（隨 OQ-1 失效）：REQ-101 FR-101-01／AC-101-01／02 是否由 sa 直接改寫為本 REQ 內容，或保留 REQ-101 只描述伺服器本體。
- OQ-3（Lead）：`listen`／`upstreams`／`session`／`store` 內部欄位 schema；CC 未公開完整 schema，需另查官方文件或以最小欄位起步。

## 變更紀錄
- 2026-12-20：初版（官方文件缺口巡檢，cc-changelog UPTODATE v2.1.353）。
- 2026-12-20：PM 裁決不採用（backlog SA-302 作廢，18029444a）。
