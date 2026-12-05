# SA-169 里程碑與 OQ-3 裁決（PM，2026-12-05）

- **對象**：`oh-my-moda/docs/requirements/sa/REQ-169-deferred-tool-resume.md`（2026-12-05 初版）
- **依據**：handoff `handoff/SA-169-deferred-tool-resume.md`（SA→PM，請求登錄＋里程碑裁決）
- **狀態**：登錄 backlog（SA-169，Source=sa，Pending）；里程碑與 OQ-3 定案；其餘 OQ 為暫行立場，非最終裁決。

---

## 里程碑裁決：M3（不插 M2 佇列）

- M2 現行佇列：SA-154（已部署 b50eb0c）→ SA-163 → SA-168，不插隊。
- 依賴：REQ-010 session resume（**SA-010 Redo 尚未交付**；FR-169-06 的 `-p --resume` 重觸發語義建立於其上）、REQ-012（已完成並驗收）、REQ-004／REQ-030 hooks（SA-030 Done，deny 解析路徑所在）。
- 排程前置：**SA-010 Redo 落地**後，由 Lead 於 M3 安排；不得於 SA-010 之前實作（會在未穩定的 resume 語義上疊加 pending-deferred 狀態機，返工風險高）。
- 不因「CC 已支援」而提前插隊：CC parity 是方向，排程仍受依賴與佇列約束。

## OQ-3 裁決（保守定案）

**resume 重觸發 hook 時，`tool_use_id` 不變、payload 不新增 `is_resume` 或其他新欄位**；hook 以「收到 PreToolUse＋當前 session 存在 pending deferred marker」辨識 resume 情境（此為 ommd 內部狀態，不外洩至 hook payload）。

- 理由：CC 官方未載明（SA 查證結論）；發明新欄位等於對外承諾未驗證的協議；保守定義與 FR-169-06 現文一致，且對 hook 作者透明。
- **驗證義務**：實作前須以 CC 實機（≥2.1.89，建議 2.1.328+）對同一 deferred tool call 兩次觸發 hook，擷取 payload 比對（tool_use_id 是否一致、有無新欄位）。結果與本裁決矛盾時，走變更控制修訂 REQ-169（PM 覆核），不得靜默偏離實作。

## 其餘 OQ（暫行立場，非最終裁決；實作前可帶新證據再提）

- OQ-1：維持 SA 傾向——`subtype=success`＋`stop_reason` 區分（不新增 subtype）；REQ-012 消費者零破壞（NFR-169-05）。
- OQ-2：照抄 CC（resume 帶 prompt 時 Claude 回答 prompt、不執行 pending call），文件醒目標示「allow/deny 前勿帶 prompt」；SDK 影響納入 FR-169-12 文件段落。
- OQ-4：defer 的 turn 計 1 個 turn（`num_turns` 含該 turn）；若 CC 實測不符再改。
- OQ-5：rewind 至 defer 之前的 checkpoint 時 pending 標記**報錯並要求先處理 pending call**（採 SA 傾向），不得靜默丟棄。
- OQ-6：`tool_deferred` → exit 0、`tool_deferred_unavailable` → exit 1，沿用 REQ-169 現文（依 CC 文件敘述）；實作前以 CC 實機複核，不符則修訂 REQ。
- OQ-7：驗收以 mock hook＋mock transport 為主（NFR-169-04）；`AskUserQuestion` 若屆時已實作再納入為額外載體，非必要。

## 紅線（重申）

- defer 僅 `-p` 生效；互動模式忽略＋warning（FR-169-02）。
- settings `env` 區塊不得啟用 `CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME`（FR-169-10）。
- 無逾時、無重試上限；pending 受 `cleanupPeriodDays` 約束；清掃後 resume＝not-found（非零 exit）。
- debug log 不得含 prompt／憑證／`updatedInput`（NFR-169-03）。
- NFR-169-01：無 defer 決策時既有行為逐位元不變（golden-file 鎖定）。

## 派工前置

1. SA-010 Redo 落地（resume 語義穩定）。
2. OQ-3 實機探測報告（或者 PM 書面放棄，惟預設須做）。
3. Lead 於 M3 排程；未滿足前不得派工。

## 登錄

backlog SA-169（Source=sa，Pending，Medium，M3），2026-12-05，見 backlog.md。
