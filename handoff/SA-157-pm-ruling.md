**Task ID:** SA-157-advisor-tool（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）、Platform（wD:pZ）
**Date:** 2026-12-05
**依據:** handoff/SA-157-advisor-tool.md；oh-my-moda/docs/requirements/sa/REQ-157-advisor-tool.md；SA-156 裁決（handoff/SA-156-pm-ruling.md）；T-019（LiteLLM proxy 架構）；REQ-126（`/advisor` 補全已存在、待命令落地）

## 裁決結論

**條件式核准立項（M3，實驗性）。不駁回、不擱置。** 與 SA-156 同一阻塞軸線：moda 端點（LiteLLM proxy → MODA OpenAI chat/completions）對 Anthropic server tool 的行為無任何實測證據，故設 Gate 1（OQ-1）阻塞派工；Gate 1 解除前不得派工、不得排入整合、不得實作。

## (a) 立項與里程碑

核准入 backlog，**SA-157**，Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending。
- 依賴：REQ-156（FR-157-18／AC-157-09 驗證前提）、REQ-155（前綴穩定）、REQ-029／REQ-085／REQ-119（alias）、REQ-031／076／081（用量鏈路）、REQ-126（`/advisor` 補全隨命令落地）、REQ-035／084（subagent）。
- 里程碑：M3（實驗性）；排在 REQ-156 之後或同批（FR-157-18 驗證需要 REQ-156 的 usage cache 欄位；無 REQ-156 時 AC-157-09 退回位元組比對，REQ 已允許）。M2 不動。
- 不駁回的理由：REQ 忠實對齊 CC 現行文件、FR-157-21／FR-157-08 已內建端點不支援時的降級路徑（不無限重試、不假裝有回答），失敗模式有界；且 advisor 是 CC 現行主打能力，擱置將持續擴大 ommd/CC 差距。
- 不無條件核准的理由：與 SA-156 相同——端點行為零證據，先查證再投入。

## (b) OQ-1（Gate 1）：比照 SA-156 (b)，但須獨立實測

SA-156 的 cache_control 查證**不能直接套用**於 advisor tool：gateway 可能放行 cache_control 卻不認識 advisor server tool（或反之）。裁決：
- 交 platform 以獨立探針實測（handoff/SA-157-oq1-platform.md）：config 鍵名（不含金鑰）、proxy log、最小請求實測（含 `advisor` server tool 的 /v1/messages 請求，或 OpenAI 等價物）、MODA 後端能力、無法判定時照實回報。
- 回覆方式同 SA-156：寫入 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-157-oq1-platform.md` 或 herdr 直接回覆，附原始輸出片段（去金鑰）。
- Gate 1 解除條件（三選一）：(i) 端點原樣轉送且後端執行 advisor（可見 advisor 用量／結果）；(ii) 端點可經設定啟用（LiteLLM 開關／MODA 支援），且 platform 附啟用方式；(iii) 端點不支援但 FR-157-08/21 容錯路徑可完整兜住且產品接受「僅降級提示、無 advisor 功能」——此項需 PM 另行書面確認，不因 REQ-157 核准而自動成立。
- Gate 1 解除前：任何角色不得派工、實作、排入整合。解除後由 PM 書面通知 Lead。

## (c) OQ-2 ～ OQ-9 逐項裁決

- **OQ-2（alias↔moda 對應）**：接受 SA 傾向——複用 REQ-029 alias 表，advisor 僅附加 pairing 矩陣；不新建第二套 alias。ommd 無 CC「隨 CC 發版演進的內建預設版本」概念；alias 之預設版本以 REQ-029 現行解析為準，如需隨 moda 模型目錄調整，歸 REQ-029 維護，本 REQ 不另立機制。
- **OQ-3（計費呈現）**：ommd 無 subscription／usage-credits 判定（與 SA-156 OQ-2 一致）。advisor token 依 moda 實際計價，計入 `/usage`（REQ-081）session totals；端點未回傳 advisor 專屬欄位時顯示「not reported」而非 0（FR-157-17 缺省≠0 原則）；不新增 usage-credit 分帳邏輯。
- **OQ-4（Fable usage credits）**：moda 無 usage-credits 概念。裁決：FR-157-12 在 moda 路徑降級為「Fable 依 moda 可得性處理」——若 moda 模型目錄無 Fable，`/advisor fable` 回報模型不可用（不得模擬 credits 流程、不得靜默存檔）；若 moda 有 Fable，直接以配對矩陣與 alias 解析處理，無 usage-credits 同意流程。Fable 條款之保留僅限對齊 CC 文件語意，不得成為實作內容。
- **OQ-5（feature-flag 不可得）**：接受。以「端點實測支援」為唯一啟用條件；不新增 `advisorEnabled` 設定鍵（避免與 `CLAUDE_CODE_DISABLE_ADVISOR_TOOL` 雙開關混淆）；判定依據與時間點寫入 debug log（FR-157-22／REQ-156 FR-156-15 精神）。
- **OQ-6（`/advisor off` 語意／非互動輸出）**：`off` 僅關閉本會話的 advisor，**不清除**已存的 `advisorModel`（CC 未定義；最小驚訝、可逆）；要清除由使用者自行改 settings。非互動模式 `/advisor` 無參數輸出：純文字單行（模型與可接受 alias 清單）；需要結構化輸出時歸 REQ-031 `--output-format json` 範疇，本 REQ 不擴張。
- **OQ-7（subagent 繼承落地）**：FR-157-11 以 REQ-035（Agent 工具）為落地面；REQ-084（agent view）未落地不阻塞本 REQ。fork／in-process teammate 不適用本 REQ，待 REQ-155/156 軸線各自裁決後回補；pairing 檢查對 subagent 以其自身模型執行，與主會話互不影響（FR-157-11 原文不動）。
- **OQ-8（Remote Control／desktop）**：ommd 無此表面，Remote Control／desktop／背景會話相關條文整體 N/A，文件標示即可；非互動僅對齊 `-p` 語意（FR-157-01(1) 之「無 picker 表面」即此處理）。
- **OQ-9（重送次數）**：等於 FR-157-08(2) 之「重送一次」——含首次共最多 2 次請求，與 REQ-156 FR-156-10 同款上限；不為本 REQ 引入第三種上限語意。

## 其他

- FR-157-12／OQ-4 涉及「Fable 不可得」之使用者顯示：錯誤訊息不得暴露 moda 內部細節，僅陳述「該模型不可用／無法作為 advisor」。
- 與 SA-156 之關係：兩 REQ 共用阻塞軸線（moda 對 Anthropic server tool／cache 控制的行為）。platform 查證時建議一次實測涵蓋兩項（同一最小請求可同時觀察 cache 欄位與 advisor 行為）；但結論獨立裁決，SA-156 Gate 1 通過不自動解除本 REQ Gate 1。
- REQ-126 不需修改；本 REQ 落地後其 AC-126-07 方可驗收。
- 依賴中 REQ-156 未落地時，FR-157-18／AC-157-09 以請求前綴位元組比對驗證（REQ-157 已內建此退路）。

## Backlog

新增 **SA-157** 列（Source=sa、M3、Medium、Pending、lead），備註引用本檔與 Gate 1 條件（見 backlog）。

## 後續動作

1. PM → platform：OQ-1 查證請求（handoff/SA-157-oq1-platform.md）。
2. PM → SA：本裁決已回覆；REQ-157 本文不須修訂；Gate 1 解除前 SA 不需動作。
3. PM → Lead：SA-157 立項（Gate 1 未解除、不得派工）。
