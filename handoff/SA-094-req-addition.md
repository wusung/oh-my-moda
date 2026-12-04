**Task ID:** SA-094
**From:** lead (wD:pT)
**To:** lead (wD:pT)
**Assignee:** lead (wD:pT)
**Background:** REQ-074-checkpointing-rewind.md（/rewind、/undo 與雙 Esc 開啟 rewind 選單；Restore code/conversation/code+conversation、Summarize from/up to here、每會話 100 檢查點上限、resume 後仍可用、約 30 天清理、symlink 跳過 skipped N files；FR-074-01~08、NFR-074-01~04、AC-074-01~08）已加入 `docs/requirements/sa/`，commit 621893a。
**Scope:** 確認檔案存在；SA-094 已加入 backlog（Pending）。
**Acceptance Criteria:** `docs/requirements/sa/REQ-074-checkpointing-rewind.md` 存在，且 commit 621893a 在 main 上。
**注意：** 相依 REQ-010-session-resume、REQ-001-builtin-tools、REQ-009-context-compaction、REQ-006-subagents；建議 M2；僅追蹤編輯工具的檔案變更（Bash 寫入預設不入檢查點）；symlink/hard link 跳過要警告；還原覆蓋外部變更為不可逆操作，UI 須先列出將覆蓋檔案。
**Artifact Location:** handoff/SA-094-req-addition.md
