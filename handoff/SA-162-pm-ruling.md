**Task ID:** SA-162-otel-telemetry（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-162-otel-telemetry.md；oh-my-moda/docs/requirements/sa/REQ-162-otel-telemetry.md；SA-156／SA-158／SA-159／SA-160／SA-161 裁決體例；AGENTS.md §4.3；ommd 現況（ommd 無任何 OTel 程式碼，2026-12-05 實測）；REQ-118／REQ-011（managed settings 先例）

## 裁決結論

**條件式核准立項（M3，觀測性批次）。無 Gate 1。全 OQ 於本裁決結案。派工前置：SA 依本裁決修訂 REQ-162 本文並合入 main；Lead 排程 SA-162 於 REQ-120（SA-129）同批。**

## (a) 立項與里程碑

核准入 backlog，**SA-162**，Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending（已登錄，commit 6350130）。

不駁回的理由：ommd 目前對外零遙測出口，REQ-120（SA-129）的 `assistant_response` 事件無 exporter 載體；CC 對標功能完整存在（monitoring-usage.md）；純本機協定、匯出至組織自有 collector、資料不經 Anthropic、不依賴 moda 端點——moda 任一相容端點皆適用，符合對標原則且無端點未知數。隱私面可控：總開關預設關、內容 gate 全預設關、managed settings 可上鎖目的地。

風險與紅線：本 REQ 觸及「把對話內容送出行程外」的能力，安全邊界即 OQ-6（managed lock）＋內容 gate 預設全關＋NFR-162-03／05／06。實作與驗收不得放寬：FR-162-01（未設總開關零外聯）、FR-162-11（預設無內容）、FR-162-14（RAW_API_BODIES 文件明示全對話歷史外洩）、FR-162-19（repo 內 .claude/settings*.json 的 telemetry env 不生效）、FR-162-25（OTEL_* 不入子行程）、NFR-162-05（metric 基數有界，prompt/路徑/命令字串不得入 metrics）。

## (b) OQ-1～OQ-7 逐項裁決

- **OQ-1（里程碑）**：納入產品線，**M3（觀測性批次）**。不依賴 moda 端點；與 REQ-120 同批排程、分開驗收。不早於 REQ-120 基礎之 exporter 介面定案（見 OQ-7）。Priority=Medium（與既有 M3 列一致）。
- **OQ-2（一期範圍）**：**一期＝FR-162-01～19、25～27**（metrics＋logs＋managed lock＋repo-env 豁免＋TRACEPARENT／環境隔離＋診斷面）。**二期＝FR-162-23/24（traces-beta）與 FR-162-20（`OTEL_LOG_MANAGED_SETTINGS`／`managed_settings_resolved`）**。理由：traces 在 CC 標明 beta；FR-162-20 會把 resolved managed settings（含可能的業務機敏值）寫入 telemetry，需 redaction 機制先成熟（NFR-162-03 文件面）再放；兩者皆不影響 metrics/logs 主幹價值。AC-162-11（traces）、AC-162-15（managed_settings_resolved）對應標註為二期驗收；其餘 AC 一期驗收。
- **OQ-3（事件命名空間）**：**照抄 `claude_code.*`**（drop-in 相容既有 CC 儀表板／alert／查詢）。文件須明示：ommd 非 Anthropic 出品，僅 wire-compatible；屬相容性設計，非冒名。
- **OQ-4（service.name）**：預設 **`ommd`**，可由 `OTEL_SERVICE_NAME` 覆寫。NFR-162-06 不變（預設不含使用者名／主機名）。
- **OQ-5（cost 單價表）**：**內建單價表＋managed settings 可覆寫**（不走外部設定檔）。理由：外部檔＝多一個失敗與供應鏈面；managed settings 覆寫已涵蓋組織客製（價目表即一組 key/value）。單價表須版本化、隨 ommd 版本更新、文件載明生效日與來源；覆寫語意照 OQ-6（managed 優先、user 層可否覆寫依 managed 定值）。REQ-162 內須註明：單價為估算、非帳務依據。
- **OQ-6（managed lock 嚴格度）**：**照抄 CC：移除衝突變數＋debug log 警告**，不拒絕啟動。與 REQ-118 fail-visible 語意一致；拒絕啟動會把組織設定錯誤變成全員斷線，爆炸半徑過大。FR-162-17／18 照案。AC-162-08 照驗。
- **OQ-7（與 REQ-120 關係）**：**分開驗收、同批排程**。REQ-120（SA-129）保持獨立 REQ 與獨立驗收（assistant_response 事件本體規格、FR-07 gate 顯示）；REQ-162 提供 exporter 基礎，REQ-162 完成後 SA-129 方可實作驗收。SA-129 現行 Pending 狀態不動，其 backlog 依賴備註由 Lead 排程時對齊（SA-162 落地前 SA-129 不得標 In Progress）。

## (c) 依賴與排序

1. **REQ-118（managed settings fail-visible）— 已 Done**，FR-162-17/20 之載體與警告語意依據。
2. **REQ-011（settings 優先序）— Done**，managed > user > local > project-env 之優先序沿用；FR-162-19 使 telemetry 變數對 repo 內 settings env 免疫。
3. **REQ-120 / SA-129 — 同批排程、分開驗收**（見 OQ-7）。
4. **REQ-081（/usage）— 非 blocking**；可共用 session 用量累計點，實作時由 Lead 裁量是否合併資料源。
5. **REQ-114（Code Mode）— 下游 consumer**，FR-114-11 於本 REQ 落地後方可接線。
6. 與 REQ-140／158／160／161 **正交**，無耦合。
7. 實作載體（opentelemetry Rust SDK vs 直接 OTLP/HTTP 客戶端 vs 內嵌 tonic）**歸 Lead 技術裁決，不在本 REQ 範圍**（REQ-162 已明示）。選型須滿足 NFR-162-01（未啟用零開銷）與 NFR-162-02（exporter 失敗不阻斷對話）。

## (d) 派工前置

1. **SA**：依本裁決修訂 REQ-162 本文——OQ-1～7 結案章節、二期範圍標註（FR-162-23/24、FR-162-20 及 AC-162-11/15 標「二期」）、OQ-5 單價表內建＋managed 覆寫之 FR 細化、OQ-3 文件聲明（非 Anthropic 出品、wire-compatible）——合入 main 後回報。
2. **Lead**：(1) 排程 SA-162 於 M3 觀測性批次，與 SA-129 同批；(2) 技術選型裁決（SDK vs 直連）與佇列上限（NFR-162-02 建議 ≤ 2048）併入派工單；(3) 排程前確認 SA-129 與 SA-162 之依賴順序（SA-162 先行或同批）。
3. 未滿足 (1)(2) 前不得派工。

## 紅線（不得放寬）

- 未設 `CLAUDE_CODE_ENABLE_TELEMETRY=1` → 零 exporter、零外聯、無背景執行緒（AC-162-01）。
- 內容 gate 全預設關；`OTEL_LOG_RAW_API_BODIES` 文件明示＝完整對話歷史外洩（FR-162-14、NFR-162-03）。
- repo 內 `.claude/settings.json`／`settings.local.json` 的 telemetry env 一律無效（FR-162-19、AC-162-09）。
- metric 不得帶無界屬性（prompt／路徑／命令字串）（NFR-162-05）。
- exporter 失敗不得阻斷／延遲對話（FR-162-05、NFR-162-02）。

## 後續動作

1. PM → SA：本裁決回覆；SA 依 (d)(1) 修訂後回報。
2. PM → Lead：SA-162 立項通知（無 Gate 1；前置見 (d)(2)）。
3. PM：backlog SA-162 備註更新（本次一併提交）。
