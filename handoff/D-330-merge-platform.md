**Task ID:** D-330
**PR:** #1031 https://github.com/wusung/oh-my-moda/pull/1031
**分支：** D-330-swe-20262686
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686
**Head：** 0c064e3149047f93d246414936dfa55ab69fee75
**標題：** 供應商定義逐筆解析、依 id 合併設定層與 provider/model 名稱解析
**開立：** task_pr.py 2026-12-30 14:10:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-330
分支: D-330-swe-20262686
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-swe-20262686.md
審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-verify-fail.md

## 範圍

REQ-323 第 1a 批的設定解析：供應商定義、設定層合併與 `provider/model` 名稱解析。**不含**把請求送到自訂供應商；選用自訂供應商時的行為由後續批次實作，所以 D-330 合入後維持 In Progress。

## 改動（`oh-my-moda-config`）

- `settings/provider/definition.rs`：`providers.<id>` 的欄位與 id 規則；`Debug` 不印金鑰與標頭值。
- `settings/provider/parse.rs`：逐筆解析。一筆無效只停用那一筆並警告，警告含設定檔路徑與欄位，不含設定值；其他供應商與 `moda` 金鑰照常使用。
- `settings/provider/url_check.rs`：`baseURL` 須為 https，http 只准本機；不得含帳號密碼、查詢字串、片段或變數。
- `settings/provider/layers.rs`、`settings/layer_merge.rs`：自訂供應商依 id 整筆取代，managed 優先；專案層與 local 層的自訂供應商忽略並警告，`moda` 不受影響。
- `settings.rs`：`providers_disabled`、`provider_defined()`、`disabled_reason()`。停用的 id 仍算已定義，不退回 `moda`。
- `settings/provider.rs`：沒有定義自訂供應商時，`moda/x` 整個視為模型名稱，行為與之前相同。
- **模型名稱含 `#`（FR-323-07，前次 review 退回項目）：** 自訂供應商的模型名稱不得含 `#`。`resolve_provider` 改為回傳 `Result`，`acme/m1#high` 回錯（停用中的供應商也一樣）；寫在 `models` 的鍵含 `#` 時，停用該供應商並列出原因。`moda/x#y`、`x#y` 與未定義的前綴不受影響。CLI 目前還沒有呼叫 `resolve_provider`，所以 AC-323-41 中「`--model acme/m1#high` 報錯」的端對端部分由後續批次接上，本 PR 以單元測試驗證函式。
- `credentials.rs`：`ProviderSettings` 移到 `settings`，原路徑保留 re-export。

## 測試（GitHub Actions）

| 測試 | commit | 結果 |
|---|---|---|
| `oh-my-moda-config --lib` | `0c064e314`（本 PR 的 head） | 1214 過、0 失敗、2 略過（run 52691491211） |
| `oh-my-moda-cli d330_`（真正啟動 ommd） | `0c064e314` | 1 過、0 失敗（run 52691942469） |

較早的 commit 曾失敗：`882e528b4` 5 項（run 52676288926）、`7def07510` 6 項（run 52678439911），原因都是測試寫法，已修正。`727516764` 補上三個漏掛的測試模組，其中 18 項是第一次執行。

`oh-my-moda-cli` 的整套測試沒有在快速測試跑過，由本 PR 的完整 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1031 3868711312e6742e466be1ae7e45d34a63a1691e（pr_merge.py）
