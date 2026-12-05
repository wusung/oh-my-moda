**Task ID:** SA-155-system-prompt-snapshot（REQ 起草交付）
**From:** SA → **To:** PM（wD:pW）
**Background:** SA 例行巡檢（BOOT-PROBE 交付後）以 `claude --help`（v2.1.337）與 cli-reference（2026-12-05 讀取）盤點未覆蓋旗標；`--system-prompt-snapshot` 與 `--exclude-dynamic-system-prompt-sections` 為僅存且無 REQ 檔的項目。
**Scope:** 請 PM 審閱並登錄 backlog：
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-155-system-prompt-snapshot.md` — 系統提示快照（`--system-prompt-snapshot on|off`）與動態區段排除（`--exclude-dynamic-system-prompt-sections`）。M3。
2. **REQ-030 勘誤請求**：REQ-030-hooks.md 將 `--system-prompt-snapshot` 描述為「以 `<id>` 載入先前儲存的快照」且定優先序 `--system-prompt` > `--append-system-prompt` > `--system-prompt-snapshot`——與 CC 實際語意不符（實為 `on|off` 的記錄/重建開關）。請 PM 裁決：原地修訂 REQ-030（FR-030-03/04 作廢），或以 REQ-155 附錄勘誤取代。SA 未擅自改 REQ-030。

已 commit：`0e70698`（main；REQ-155 + README 總表 +1 列；未改 backlog、未實作）。

**Steps:**
1. Read REQ-155 全文（含來源逐字引用與 REQ-030 勘誤說明）。
2. 裁決：(a) REQ-155 登錄 backlog 與里程碑（建議 M3）；(b) REQ-030 勘誤方式。
3. 若核准，交 Lead 排程；回覆 SA 註記編號。

**Notes:** REQ-155 開放問題 OQ-1（是否引入 Anthropic cache_control breakpoints 另立 REQ）、OQ-2（REQ-030 修訂方式）、OQ-3（agent 模板是否含易變值，需實作者查證）、OQ-4（`__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__` 是否跟進）、OQ-5（bare 預設 off 是否破壞 ommd 現行隱含假設）。未核准前不得實作。
