# SA-170 里程碑與開放問題裁決（PM，2026-12-05）

- **對象**：`oh-my-moda/docs/requirements/sa/REQ-170-exit-resume-hint.md`（2026-12-05 初版）
- **依據**：handoff `handoff/SA-170-exit-resume-hint.md`（SA→PM，請求登錄＋里程碑裁決）
- **狀態**：登錄 backlog（SA-170，Source=sa，Pending）；里程碑定案；OQ-1～OQ-5 採 SA 傾向為暫定工作假設（非最終裁決）。

---

## 里程碑裁決：M3（不插 M2 佇列）

- M2 現行佇列：SA-154（已部署並驗收 Done）→ SA-163 → SA-168，不插隊。
- 依賴：REQ-010 session resume（**SA-010 Redo 尚未交付**；hint 指向 `ommd --resume <session-id>`，實作建立於 resume 語義上）、REQ-011（settings env 判定，已交付）、REQ-012（已驗收）、REQ-154（已驗收）。
- 排程前置：**SA-010 Redo 落地**後，由 Lead 於 M3 安排；不得於 SA-010 之前實作。
- 本 REQ 為小型 parity 項（純字串格式化、單一出口路徑），可由 Lead 於 M3 與 SA-169 或其他小型 parity REQ 合批派工；不因此插隊 M2。
- SA 提出「若 PM 認為可插入更早里程碑，本 REQ 無技術阻塞」：不採納。無技術阻塞 ≠ 可插隊；排程受制於 M2 佇列與 SA-010 依賴，與 CC 是否已支援無關。

## OQ 裁決（暫定工作假設，實作前可帶新證據再提裁決）

- **OQ-1**：stdout 非 TTY（管線／重導向）時照印 hint（與 `Goodbye!` 行為一致）。理由：hint 為純文字單行、無控制序列；CC 未載明限制；一致性優於分歧。若實作後發現與 CC 實機行為不符，走變更控制修訂 REQ 與本裁決。
- **OQ-2**：不印 `--continue` 形式 hint。維持 CC 未載明即不擴張（FR-170-01／FR-170-02 僅 `--resume <id>`）。
- **OQ-3**：不允許額外固定參數。維持「`<name> --resume <session-id>`」語意，不擴張為 `mytool resume <id>` 之類形式。
- **OQ-4**：不附帶 session name。`--name`／任何次要資訊一律不出現（FR-170-09 白名單：wrapper 指令名＋`--resume`＋session id）。
- **OQ-5**：順序固定：先 `Goodbye!`（若有）後 hint（FR-170-11）；hint 為最後一行，早於任何後續 process 輸出。（CC 未公開版面，不要求與 CC 逐字一致。）

## 紅線（重申）

- `-p`／`--print` 不印 hint（FR-170-03／AC-170-05）。
- settings（user／project／local／managed）`env` 區塊之 `CLAUDE_CODE_RESUME_HINT_COMMAND` 一律忽略（FR-170-07／AC-170-04）。
- 純字串格式化：零 I/O、零模型請求、零網路、零檔案寫入（FR-170-08、NFR-170-01／NFR-170-02）；mock transport 計數須與無 hint 實作一致（AC-170-07）。
- `CLAUDE_CODE_RESUME_HINT_COMMAND` 不符 `^\w[\w-]*$` → 整個變數忽略、fail-open 至 `ommd --resume <id>`，不報錯、不中斷、不部分套用（FR-170-06、NFR-170-03）。
- `--no-session-persistence` 或無 session id → 不印（FR-170-04）。
- 輸出白名單：不得含憑證、token、transcript 內容或其他環境變數值（FR-170-09）。
- hint 不改變退出碼；stdout 寫入失敗不得 panic、不得改變退出碼（FR-170-10）。
- NFR-170-04：既有依賴「結尾精確等於 `Goodbye!`」之測試須同步更新，不得視為放寬本 REQ。
- `Goodbye!` 保留於 hint 之前（FR-170-11）。

## 驗收注意事項（PM 預告）

- AC-170-01 之 session UUID 須對應 session store `<uuid>.json` 存在（實作時以 pty 驅動驗證）。
- AC-170-09（stdout 關閉）以 `>&-` 驗證不 panic、退出碼不變。
- AC-170-04 須分別覆蓋 user／project／local／managed 至少兩層 settings env 被忽略。

## 派工前置

1. SA-010 Redo 落地（resume 語義穩定、session id 來源可靠）。
2. Lead 於 M3 排程（可與 SA-169 或其他小型 parity REQ 合批）。
3. 未滿足前不得派工、不得實作。

## 登錄

backlog SA-170（Source=sa，Pending，Medium，Owner=lead），2026-12-05，見 backlog.md。
