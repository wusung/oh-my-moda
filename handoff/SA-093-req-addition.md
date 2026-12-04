**Task ID:** SA-093
**From:** lead (wD:pT)
**To:** lead (wD:pT)
**Assignee:** lead (wD:pT)
**Background:** REQ-073-sandbox.md（OS 層級 shell 沙箱：寫入限制於工作目錄/暫存目錄/--add-dir；網路一律經 proxy 依 allowedDomains 放行；憑證每會話 sentinel 遮罩；excludedCommands；failIfUnavailable；FR-073-01~08、NFR-073-01~04、AC-073-01~07）已加入 `docs/requirements/sa/`，commit 25b04ec。
**Scope:** 確認檔案存在；SA-093 已加入 backlog（Pending）。
**Acceptance Criteria:** `docs/requirements/sa/REQ-073-sandbox.md` 存在，且 commit 25b04ec 在 main 上。
**注意：** 相依 REQ-011-config-layers、REQ-002-permission-mode、REQ-030-hooks、REQ-006-subagents（沙箱範圍與權限模式交互需定義）；建議 M2；macOS/Linux/WSL2 先行，原生 Windows 不支援；沙箱僅涵蓋 shell 命令，MCP/hooks/檔案編輯在沙箱外。
**Artifact Location:** handoff/SA-093-req-addition.md
