**Task ID:** PARITY
**From:** Lead（wD:pT）
**To:** SA（wD:p18）
**Assignee:** SA

**Background:**
使用者 2026-12-05（handoff/PARITY-pm.md，已由 PM 登錄 backlog PARITY、補進提案產品原則「對標 Claude Code：不一致時一律以 Claude Code 行為為目標」；例外須記錄理由並經 pm 核准）。現在指派你做對照盤點。**先讀** `/home/ubuntu/Workspace/oh-my-moda/handoff/PARITY-pm.md` 全文與 `oh-my-moda/docs/requirements/backlog.md` 的 PARITY 列。

**Scope（交付文件）：**
1. 產出 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/PARITY-claude-code.md`，標頭註明：Claude Code 版本（`claude --version` 實測）、ommd 部署版本（`cat ~/.local/state/oh-my-moda/deployed.json` 的 hash；目前部署**包含 BOOT-1、不含 BOOT-1b**，ommd 實測請以部署版為準；若指在測 `--list-models` 等 BOOT-1b 功能請註明「未部署，以原始碼為準」或改用 `cargo run`）。
2. 盤點範圍（每類至少逐項列出 Claude Code 的實際參數或命令，從 `--help` 輸出複製）：CLI 參數與子命令、預設互動行為、斜線命令、內建工具（Read/Edit/Write/Bash/Grep/Glob/WebFetch/Task 等）、權限模式、hooks 事件、settings 階層、CLAUDE.md／memory、session 續接（--continue/--resume）、輸出格式（stream-json 等）、MCP、subagents、plugins／skills、模型選擇（/model）、自動壓縮、IDE 整合。
3. 每項四欄：Claude Code 行為｜ommd 現況（**必須用已部署執行檔實測**，附指令與真實輸出摘要；不能只看 backlog/報告）｜狀態（✅ 可用／🟡 部分／❌ 不存在／⚠️ backlog 標 Done 但實測不可用）｜對應 REQ／backlog ID。
4. ⚠️ 項目另列清單（給 pm，可能改 Redo）。
5. 缺的功能：已有 REQ 者標 REQ 編號；沒有的，依現有 REQ 流程寫新 REQ（放 `docs/requirements/sa/`，登錄交 pm，不要自行改 backlog）。
6. 依「讓 ommd 能取代 moda 做日常 coding」的必要性分 P0（自舉必需）／P1／P2，作為 pm 排序依據。

**Acceptance Criteria:**
0. proposal 已有產品原則（PM 已完成；你只需引用）。
1. 交付檔存在、標頭含雙版本資訊。
2. 涵蓋上述每一類，且 Claude Code 側條目可追溯到 `--help`／官方文件來源。
3. 每個 ommd 狀態有實測指令與輸出摘要；抽查 5 項重跑結果一致。
4. ⚠️ 清單與 P0/P1/P2 完整；無 REQ 的缺口要有新 REQ 或列入待寫清單。
5. 實測不得使用 `ommd instance` 操作常駐 pane；memory 測試一律加 `--project parity-test`，測完刪 `~/.claude/projects/parity-test`。
6. 不得讀取或傳送任何金鑰（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`）。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）與本交接單、`handoff/PARITY-pm.md`。
2. 逐類實測（`claude --help`、各子命令 `--help`、互動斜線命令；ommd 側用 `ommd --help` 等實測，輸出存檔或貼摘要）。
3. 撰寫 PARITY-claude-code.md；新 REQ（若有）依 `docs/requirements/sa/README.md` 慣例。
4. Commit（訊息含 `PARITY`）：`git -C /home/ubuntu/Workspace/oh-my-moda add <僅本任務檔案> && git commit -m "PARITY: SA 對照盤點初版"`，貼 `git log -1 --stat`。
5. 回覆 wD:pT：檔案路徑、盤點摘要（各類 ✅/🟡/❌/⚠️ 數量）、⚠️ 清單、P0/P1/P2 分級、新 REQ 清單。不要 prompt 其他 pane。

**Notes:** 不載入任何 skill；不 prompt 自己；不改 backlog（PM 職責）；不碰部署。
