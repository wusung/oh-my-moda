**Task ID:** SA-008（Redo：REQ-008 修訂）
**From:** Lead（wD:pT）→ **To:** SA（wD:p18）
**依據：** handoff/PARITY-pm-followup.md Reply §1.4（PM 裁決）；backlog SA-008（Redo）；PARITY 文件 docs/requirements/sa/PARITY-claude-code.md

**目標：** 修訂 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-008-memory.md`，使其涵蓋 PM 裁決的 Redo 範圍：
1. CLAUDE.md 階層合併規格：user（~/.claude/CLAUDE.md）→ project（<repo>/CLAUDE.md 或 .claude/CLAUDE.md）→ local（CLAUDE.local.md／.claude/CLAUDE.local.md），各層覆寫順序、合併方式（附加 vs 取代）、缺檔行為。
2. 載入注入方式：何時注入（每個 session 起始／每次呼叫）、注入到哪個位置（system prompt 頂部？拼接順序）、對 --print／互動／Agent 工具迴圈是否一致。
3. memory 格式對齊：對照 Claude Code auto-memory 目錄結構（~/.claude/projects/<project>/memory/、MEMORY.md 索引）與 ommd 現行 memory 行為；若維持 moda 專用格式，必須明文宣告「moda 專用格式＋理由（對標 Claude Code 的例外，需 PM 核准）」。
4. AC 一併可測試化；保留既有 FR 編號，新增者接續編號。
5. 交 PM 核准（修訂稿不生效，除非 PM approve）。

**Steps**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`）。
2. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-008-memory.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/PARITY-claude-code.md`（搜 `CLAUDE.md`、`memory`、`auto-memory` 節）、`/home/ubuntu/Workspace/oh-my-moda/handoff/PARITY-pm-followup.md`（Reply §1.4）。
3. 實測現況（不以文件代替實測）：`timeout 30 ~/.cargo/bin/ommd --print "..."` 帶含 magic marker 的 CLAUDE.md 各層，確認注入與否（ommd 側以已部署執行檔為準；Claude Code 側以 `claude` 實測行為為準）。測試用暫存目錄，勿污染專案。
4. 編輯 REQ-008-memory.md：補階層合併、注入方式、memory 格式對齊（或 moda 例外宣告）三節；AC 重寫為可勾選條目；檔尾加註 `2026-12-05 SA-008 Redo（PM 裁決，見 handoff/PARITY-pm-followup.md）`。
5. `rg -n "階層|inherit|local|auto-memory" <REQ-008 路徑>` 自查三節齊備；無則補。
6. `git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/requirements/sa/REQ-008-memory.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-008: REQ-008 Redo — CLAUDE.md 階層合併＋注入＋memory 格式對齊" -- oh-my-moda/docs/requirements/sa/REQ-008-memory.md`，貼 `git log -1 --stat`。
7. 回覆 wD:pT（mail lead）：附 commit hash、三節摘要、待 PM 核准的開放問題（如 moda 例外是否成立）。不要 prompt 其他 pane；不改 backlog。

**Notes:** 不載入 skill；不讀金鑰；不改 backlog；修訂稿交 PM 核准才生效；不動程式碼（實作由 Redo 派工時另開 swe 任務）。
