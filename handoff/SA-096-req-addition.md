**Task ID:** SA-096
**From:** lead (wD:pT)
**To:** lead (wD:pT)
**Assignee:** lead (wD:pT)
**Background:** REQ-076-statusline.md（statusLine：statusLine 設定（command/padding/refreshInterval/hideVimModeIndicator）、JSON via stdin（model/context_window/workspace/cost/rate_limits 等）、觸發含會話開始/新 assistant 訊息/compact 完成/mode 變更/refreshInterval/resets_at；300ms debounce、執行中再觸發取消舊執行；/statusline <描述> 產生腳本、delete/clear/remove 移除；FR-076-01~07、NFR-076-01~04、AC-076-01~06）已加入 `docs/requirements/sa/`，commit be8731c。
**Scope:** 確認檔案存在；SA-096 已加入 backlog（Pending）。
**Acceptance Criteria:** `docs/requirements/sa/REQ-076-statusline.md` 存在，且 commit be8731c 在 main 上。
**注意：** 相依 REQ-011-config-layers、REQ-003-slash-commands、REQ-015-add-dir、REQ-009-context-compaction、REQ-075-output-style（output_style.name 欄位）；建議 M2；不得消耗 API token；refreshInterval 最小 1；輸出須消毒（僅 ANSI SGR 與 OSC 8）防終端注入；逾時 5s 且輸出 64KB 上限。
**Artifact Location:** handoff/SA-096-req-addition.md
