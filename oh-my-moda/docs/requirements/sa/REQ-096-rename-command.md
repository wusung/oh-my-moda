# 功能說明
`/rename [name]` 重新命名目前會話並把新名稱顯示在提示字元列；無參數時依對話歷史自動生成名稱；亦可於非互動模式（`-p`）使用；可在所有 rename 入口（含 claude.ai 與桌面 App）統一生效。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `/rename [name]`：Rename the current session and show the name on the prompt bar. Without a name, auto-generates one from conversation history. Also available in non-interactive mode (`-p`)。{: .doc}
- From every rename surface, including claude.ai and the desktop app, Claude Code replaces control and invisible characters in the new name with spaces and caps the name at 200 characters. If the name is empty once invisible characters are removed, Claude Code rejects it and shows `That name is empty once invisible characters are removed. Usage: /rename <name>`。The character replacement and length cap require Claude Code v2.1.221 or later。{: .doc}

# 使用者故事
作為同時跑多個會話的使用者，我想給每個會話一個有意義的名字（如 `fix-auth-token`），方便在 session picker 與 agent view 辨識；名字中的控制字元不該讓終端機顯示壞掉。

# 功能需求 (FR)
- FR-096-01：系統必須實作 `/rename [name]`：有 name → 設為會話名並顯示於 prompt bar；無 name → 依對話歷史自動生成。
- FR-096-02：新名稱於所有 rename 入口（CLI、claude.ai、桌面 App）一致套用：移除控制字元與不可見字元（替換為空白）、長度上限 200 字元（v2.1.221+）；過濾後為空 → 拒絕並顯示 `That name is empty once invisible characters are removed. Usage: /rename <name>`。
- FR-096-03：`-p` 非互動模式必須支援 `/rename`（如 `claude -p "/rename my-task"`）。
- FR-096-04：名稱變更須持久化到會話記錄（resume/picker 後仍顯示新名稱）；自動生成的名稱亦須固化（不隨後續對話改變，除非再次 `/rename`）。

# 非功能需求 (NFR)
- NFR-096-01：名稱處理不得注入終端機控制序列（過濾/轉義所有 C0/C1 控制字元與 bidi 控制符）。
- NFR-096-02：200 字元為硬上限；超出截斷策略與計數單位（UTF-8 字元 vs code unit）需一致——以 Unicode code point 計（依文件未明示，見開放問題）。

# 驗收條件（可測試）
- AC-096-01：`/rename my task` → prompt bar 顯示 `my task`（位置為上分隔線右端，見 REQ-207 FR-207-15；2026-12-23，D-195）；`claude --resume` 的 session 清單見同名。
- AC-096-02：`/rename`（無參數）→ 產生非空自動名稱且提示列顯示之。
- AC-096-03：`/rename $'a​b'`（含零寬字元）→ 儲存為 `a b`（零寬替換為空格）或依實作文件行為，且不含不可見字元。
- AC-096-04：`/rename` 僅含控制字元 → 拒絕並顯示官方錯誤訊息。
- AC-096-05：201+ 字元名稱 → 截斷至 200 字元。
- AC-096-06：`claude -p "/rename ci-check"` 後以 `claude -p "/rename"` 或於 picker 確認名稱生效。

# 相依
- REQ-038-resume（會話名稱的持久化與 picker 顯示）。
- REQ-003-slash-commands（指令解析）。

# 建議里程碑
M3 — 小型 UX 指令，與會話管理同批。

# 開放問題
- 自動生成名稱的演算法（截斷首個 prompt？摘要？）文件未述明。
- 200 字元上限的計數單位與截斷策略未述明。
