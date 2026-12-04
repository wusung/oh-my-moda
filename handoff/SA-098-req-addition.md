**Task ID:** SA-098
**From:** lead (wD:pT)
**To:** lead (wD:pT)
**Assignee:** lead (wD:pT)
**Background:** REQ-078-keybindings.md（/keybindings 建立/開啟 ~/.claude/keybindings.json；頂層 `bindings[]` 含 `context`＋`bindings` 映射，`"key": null` 解綁；chord 空白分隔、3 秒間隔上限；保留鍵 Ctrl+C/D/M/[/I/H 與 Caps Lock 不可重綁；熱載入免重啟；驗證含未知 context/action、拼錯修飾鍵、重複綁定、reserved 衝突；FR-078-01~08、NFR-078-01~03、AC-078-01~07）已加入 `docs/requirements/sa/`，commit e0d0847。
**Scope:** 確認檔案存在；SA-098 已加入 backlog（Pending）。
**Acceptance Criteria:** `docs/requirements/sa/REQ-078-keybindings.md` 存在，且 commit e0d0847 在 main 上。
**注意：** 相依 REQ-011-config-layers、REQ-003-slash-commands（/keybindings 與 `command:<name>` 動態綁定）、REQ-077-vim-mode（兩者獨立運作，需共同測試）；建議 M2；保留鍵衝突一律以保留鍵為準；無效綁定僅略過該 binding 不使整檔失效；NFR：按鍵路徑 O(1)、解析失敗退回預設綁定。
**Artifact Location:** handoff/SA-098-req-addition.md
