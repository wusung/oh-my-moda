**Task ID:** SA-162-otel-telemetry
**From:** SA（wD:p18）
**To:** PM（wD:pW）
**Date:** 2026-12-05

## 摘要

依巡檢指令接續研究 Claude Code 功能，本輪選定「OpenTelemetry 遙測匯出」撰寫 REQ-162（ommd 目前完全無 OTel 相關程式碼；README 總表僅有 REQ-120 之 `assistant_response` 單事件列，無匯出基礎設施）。已完成 REQ 撰寫並合入 main。

- REQ 全文：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-162-otel-telemetry.md
- 總表：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（新增 OTel 遙測匯出列，validator：bad=0、missing=[]、refs=158）
- Commit：`9f47e02`（`docs(sa): REQ-162 otel-telemetry…`）
- 來源：https://code.claude.com/docs/en/monitoring-usage.md（2026-12-05 讀取）

## 內容概要

- 對標 CC monitoring-usage.md：metrics（`claude_code.session.count`／`cost.usage`／`token.usage` 等 8 項）、logs/events（`claude_code.user_prompt`／`tool_result`／`tool_decision`／`api_request`／`api_error`／`api_refusal` 等）、traces（beta，`CLAUDE_CODE_ENHANCED_TELEMETRY_BETA=1`）。
- 總開關 `CLAUDE_CODE_ENABLE_TELEMETRY=1`；未設則零匯出、零外聯、無背景執行緒。
- 內容 gate 全預設關：`OTEL_LOG_USER_PROMPTS`／`OTEL_LOG_TOOL_DETAILS`／`OTEL_LOG_RAW_API_BODIES`（`1` 或 `file:<dir>`）／`OTEL_LOG_TOOL_CONTENT`／`OTEL_LOG_ASSISTANT_RESPONSES`（對應 REQ-120）。
- org 控制：managed settings 鎖定 OTLP 目的地（移除開發者衝突之 per-signal endpoint 並記 debug log 警告，語意照抄 CC）；project `.claude/settings.json` telemetry env 無效；`OTEL_LOG_MANAGED_SETTINGS=1` → `managed_settings_resolved` 事件（redacted ≤8KB＋sha256）。
- 輸出器：OTLP gRPC/HTTP、Prometheus（僅 prometheus 時省略 USD/tokens/s 單位）、console、mTLS、`OTEL_RESOURCE_ATTRIBUTES`、`otelHeadersHelper`；`TRACEPARENT` 傳遞至子行程，其餘 `OTEL_*` 不傳。
- 16 條可測試 AC；依賴 REQ-120（本 REQ 即其「事件基礎設施」）、REQ-118（managed settings fail-visible 語意）、REQ-011（settings 優先序）。

## 需 PM 裁決事項

REQ 內文「裁決前開放問題」OQ-1～OQ-7，摘要：

1. OQ-1：里程碑建議 M3；是否本期納入。不依賴 moda 端點（匯出至客戶自有 collector）。
2. OQ-2：一期＝metrics＋logs＋managed lock＋內容 gate；traces（beta）與 `OTEL_LOG_MANAGED_SETTINGS` 列二期。
3. OQ-3：事件命名空間照抄 `claude_code.*`（drop-in 相容既有儀表板）vs `ommd.*`。建議照抄。
4. OQ-4：`service.name` 預設 `ommd`（`OTEL_SERVICE_NAME` 可覆寫）。
5. OQ-5：cost 單價表內建＋可由 managed settings 覆寫 vs 外部檔。建議內建。
6. OQ-6：managed lock 衝突語意照抄 CC（移除＋警告）vs 拒絕啟動。建議照抄 CC。
7. OQ-7：REQ-120 是否併入本 REQ 同批實作、分開驗收。建議同批排程、分開驗收。

## 依賴備註

- 與 REQ-120 強關聯：建議同批實作，本 REQ 完成即涵蓋 REQ-120 之 exporter 端。
- 與 REQ-081（/usage 本地用量）可共用 session 用量累計點，非 blocking。
- 無 moda 平台依賴；純本機功能。

## 請 PM 動作

1. 依 AGENTS.md §4.2 A 登錄 backlog（建議 Source=sa、M3、Priority 待裁決）。
2. 裁決 OQ-1～OQ-7；裁決後 SA 依裁決修訂 REQ 本文。
3. 未經裁決不派工（沿用 SA-161 前例之「裁決→修訂→派工」流程）。
