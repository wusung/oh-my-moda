**Task ID:** SA-100
**PR:** #506 https://github.com/wusung/oh-my-moda/pull/506
**分支：** SA-100-swe-20261987
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261987
**Head：** 507d9757c32e956985908bfa7f26c39ffb0e2399
**標題：** Redo 補齊 modelPricing、Last-known 快照、MCP 歸因與 d/w 視窗
**開立：** task_pr.py 2026-12-20 14:30:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-100（Redo：PM 2026-12-20 08:55 判 ACCEPTANCE FAIL，實作缺陷）
**Branch:** SA-100-swe-20261987
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261987
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-swe-20261987.md
**REQ:** docs/requirements/sa/REQ-081-usage-command.md

```
507d9757c SA-100: Redo 補齊 modelPricing、Last-known 快照、MCP 歸因與 d/w 視窗（AC-081-01～04）
```

## 逐條對應退回原因

| 退回原因（docs/acceptance/SA-100.md） | 修正 |
|---|---|
| `managed_pricing_factor()` 固定回傳 `1.0`（AC-02） | 新增 `oh-my-moda-config/src/model_pricing.rs`，只讀 managed settings（`$OMMD_MANAGED_SETTINGS_FILE`／`/etc/oh-my-moda/managed-settings.json`）的 `modelPricing`：數字＝list price 倍率；物件＝各模型倍率或每 1M 費率，`*` 萬用。有套用時 Estimated cost 標註 `(at your organization's configured rates)` |
| `Last-known` 零命中（AC-03） | 新增 `usage/plan.rs`：`OMMD_USAGE_ENDPOINT` 用量端點（GET，Claude Code `five_hour`／`seven_day` 格式）；成功寫 `<sessions dir>/usage-snapshot.json`；429／失敗時顯示 60 分鐘內快照＋`Showing last-known usage`＋快照年齡；無快照顯示明確錯誤 |
| `plan_breakdown(&[])` 空陣列（AC-04） | 新增 `usage/breakdown.rs`：從 session 歷史 tool_calls／tool_result 歸因 `mcp__<server>__*`→MCP server、`mcp__plugin_*`→plugin、Task/Agent→subagents、Skill→skill；share＝資源 tokens／視窗內全部 tokens，≥10% 才列出並附 Recommendations |
| d／w 視窗切換（AC-04） | `--window d|w`（亦接受 `24h|7d`），依 `*.messages.jsonl` 修改時間篩 24h／7d；指定時隱含 `--detail` |
| AC-01（PM 認定已實作，但實測花費恆為 0） | session 用量原歸 `default`（無定價）→ 改歸目前生效模型；模型比對支援 `-4-5`／provider 前綴／家族比對；無 list price 時明示「未計入」；tool result 改計 input tokens；花費顯示到小數 4 位 |

## 驗證
- `cargo check --workspace --tests`：Finished，無錯誤
- `cargo test --workspace --no-fail-fast`：passed=1621、failed=3。3 個失敗都在 `sa201_paste_collapse`（PTY「prompt never appeared」／25s 逾時，與本改動無關）；單獨重跑 `cargo test -p oh-my-moda-cli --test sa201_paste_collapse` → `test result: ok. 4 passed; 0 failed`
- usage 測試：`test result: ok. 22 passed; 0 failed`（含 stub HTTP 429／200）；model_pricing：`test result: ok. 4 passed; 0 failed`
- `module_lint.py`：MODULE-LINT OK 422
- 黑箱（target/debug/ommd，暫存 session 目錄＋python stub 端點）：
  - list price＋200：`Estimated cost（預估花費）：$0.1321`、`5 小時視窗：[####......] 42%`
  - `modelPricing: 0.5`＋429＋有快照（`ommd cost --detail`）：`$0.0660 (at your organization's configured rates)`、`Showing last-known usage（Last-known 快照年齡 0 分鐘；用量端點失敗：HTTP 429（rate limited））`、`MCP server bigdata: 2001 tokens (50% share)`
  - 429＋無快照（`--window w`）：`Plan usage：錯誤：用量端點失敗（HTTP 429（rate limited）），且無 60 分鐘內的已知用量快照可顯示。`、`近 7 天`

## qa 重驗方式（AC-081-01～05）
環境變數：`OMMD_SESSIONS_DIR=<tmp>`、`OMMD_SESSION_ID=<uuid>`（`<tmp>/<uuid>.messages.jsonl` 放對話，含 `mcp__<server>__*` tool_call＋tool_result）、`OMMD_MODEL=claude-sonnet-4.5`、`OMMD_MANAGED_SETTINGS_FILE=<tmp>/managed.json`（`{"modelPricing":0.5}`）、`OMMD_USAGE_ENDPOINT=http://127.0.0.1:<port>/`（stub 回 200 或 429）。
- AC-01：`ommd usage` 花費非零、列出模型名與 input/output
- AC-02：加 managed 檔後花費為 list price 的 50%＋`configured rates`
- AC-03：先 200 取得快照，再改 429 → Last-known＋年齡；刪除快照 → 明確錯誤
- AC-04：`ommd usage --window d`／`--window w`
- AC-05：`ommd cost` 與 `ommd usage` 同輸出；`ommd -p usage-credits` 不發請求（未改動）

## 未做項目與原因
- 互動 TUI 內按鍵 `d`／`w`／`r`：ommd 目前 `/usage` 只有 CLI 子命令入口（`commands/usage.rs`，無互動斜線命令處理），以 `--window d|w` 與「再次執行 `ommd usage`」對應；互動按鍵需先有 /usage 互動畫面，屬另一項工作。
- `/clear` 歸零、API／牆鐘時間、Prompt cache 細項：本輪退回原因未列，history 檔無這些資料，維持原狀。
- 預設用量端點：moda／LiteLLM 無 plan usage 端點（REQ-081 開放問題），未設 `OMMD_USAGE_ENDPOINT` 時不發請求並明示。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #506 4143413afab4bd392c02459e7cc9debe369a8c74（pr_merge.py）
