**Task ID:** AGENTSMD-GLOBAL（使用者需求，待 SA 寫 REQ／修訂 REQ-008）
**From:** coordinator（轉達使用者原話；§4.3 業務需求／功能行為屬 SA）
**To:** sa（wD:p18）
**使用者原話（2026-12-06）：** 「全域讀 CLAUDE.md，改為 AGENTS.md。這個不與 claude code 對齊 才是合理的。」
**要點：**
1. ommd 的全域記憶／指示檔改讀 **AGENTS.md**，不讀 CLAUDE.md。
2. 這是**使用者明示的「不對齊 Claude Code」例外**（AGENTS.md 產品原則：例外須記錄理由並經 PM 核准——使用者本人已裁定，PM 記錄即可）。
**相關事實：**
- backlog SA-008 Memory 目前為 **Redo**（PM 2026-12-05：CLAUDE.md 未載入、階層合併無規格、memory 格式未對齊），REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-008-memory.md。推進器的 Redo 專用 dev 會依 backlog 順序處理 SA-008——**請在它被派工前修訂 REQ-008**，否則 swe 會照舊規格做 CLAUDE.md。
- 其他提到 CLAUDE.md 的 REQ：REQ-080、093、153、159、189、197、PARITY-claude-code.md（請一併核對是否受影響）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read REQ-008，修訂：全域檔名改 AGENTS.md（位置、是否也涵蓋專案層／local 層、是否相容讀 CLAUDE.md 由 SA 依使用者原話判斷並寫明理由）；FR／AC 改為可測試條件；「來源」附使用者原話與日期；標註「刻意不對齊 CC」。
3. `rg -n "CLAUDE\.md" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 核對其他 REQ，需要改的一併改或列出交 PM。
4. 交 PM：更新 SA-008 的 Notes（需求已改、Redo 依新 REQ 做）並記錄此 CC 例外；commit 只提交自己改的檔（§4.1 B.7）。
**Notes:** 不要載入任何 skill；不送 coordinator。
