**Task ID:** PARITY（使用者需求：對標 Claude Code；SA 盤點 Claude Code 現有功能與 ommd 實作的對照）
**From:** coordinator（使用者需求）
**To:** pm
**Assignee:** pm（wD:pW）登錄 → lead（wD:pT）指派 sa（wD:p18）
**Background:**
使用者 2026-12-05 原話：「要對標 claude code 。派 sa 去 study claude code 的現有功能， 與現在實作的作能對比」。

前情：使用者問「claude code 預設就 interactive 對嗎？為何 ommd 不預設？」coordinator 實測部署版 ommd（df0bdb1）：
- `ommd`（不帶參數）→ 印出 `Hello, moda!` 和說明後結束，沒有進入互動模式。
- `--print <PRINT>` 的說明是「Print the given text and exit」（原樣印出），跟 Claude Code 的 `-p`（呼叫模型、回答後結束）語意不同。
- 說明開頭是 `Usage: oh-my-moda-cli`，不是 `ommd`。

另外，backlog 有 75 項 Done，但部署版 ommd 不會呼叫模型（見 handoff/BOOT-pm.md）。所以 Done 狀態不代表 CLI 上實際可用，對照時必須實測。

**Scope:**
1. **立即併入 BOOT-1**（使用者已確認要對標 Claude Code）：
   - `ommd` 不帶參數 → 進入互動模式。
   - `ommd "問題"` → 進入互動模式，並以該問題當第一句。
   - `-p/--print "問題"` → 呼叫模型、回答後結束。
   - 說明的 Usage 顯示 `ommd`。
   - `--interactive` 要保留成別名或移除，由 lead 決定。
2. **SA 對照盤點**（新任務 PARITY，由 lead 指派 sa）：
   - 依據：本機 Claude Code 2.1.337（`claude --help`、各子命令 `--help`、互動模式的斜線命令清單），以及 Claude Code 官方文件。
   - 盤點範圍至少涵蓋：CLI 參數與子命令、預設互動行為、斜線命令、內建工具（Read/Edit/Write/Bash/Grep/Glob/WebFetch/Task 等）、權限模式、hooks 事件、settings 階層、CLAUDE.md／memory、session 續接（--continue/--resume）、輸出格式（stream-json 等）、MCP、subagents、plugins／skills、模型選擇（/model）、自動壓縮、IDE 整合。
   - 每項記錄四欄：Claude Code 行為、ommd 現況、狀態、對應的 REQ／backlog ID。
     - ommd 現況必須用**已部署的執行檔**實測，附指令與真實輸出。不能只看 backlog 或報告。
     - 狀態填：✅ 可用／🟡 部分／❌ 不存在／⚠️ backlog 標 Done 但實測不可用。
   - ⚠️ 項目另列清單交給 pm（可能需要改成 Redo）。
   - 缺的功能：已有 REQ 的標出 REQ 編號；沒有 REQ 的由 sa 依原流程寫新 REQ 交給 pm。
   - 最後依「讓 ommd 能取代 moda 做日常 coding」的必要性分成三級：P0（自舉必需）、P1、P2，作為 pm 排序的依據。
3. 完成後由 pm 依對照表排序；BOOT 系列仍然最優先。

**產品原則**（使用者 2026-12-05 原話：「不一致時，應該對標 claude code 功能為目標」）：
- ommd 與 Claude Code 行為不一致時，一律以 Claude Code 的行為為目標，包括參數名稱、預設值、輸出格式、斜線命令、設定檔位置。
- 既有 REQ、backlog 或實作與 Claude Code 衝突時，視為待修正的缺口，不視為設計差異。
- 只有 moda 平台本身的需要可以例外，例如模型清單來自 moda 端點。例外必須記錄理由，並經 pm 核准。
- sa 的對照表中，不一致項目一律標 🟡 或 ❌，並註明「依原則以 Claude Code 為準」。
- pm 把此原則寫進 `oh-my-moda/docs/requirements/proposal-oh-my-moda.md`，作為所有 REQ 與驗收的判準。

**Acceptance Criteria:**
0. `rg -n '對標 Claude Code|以 Claude Code' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/proposal-oh-my-moda.md` 有輸出，內容含上述產品原則與例外規則。
1. 交付 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/PARITY-claude-code.md`，標頭註明 Claude Code 版本與 ommd 部署 hash。
2. 涵蓋 Scope 2 列出的每一類，每類至少逐項列出 Claude Code 的實際參數或命令（從 `--help` 輸出複製）。
3. 每個 ommd 狀態都附實測指令與輸出摘要。抽查 5 項重跑結果要一致。
4. ⚠️ 清單與 P0/P1/P2 分級完整；沒有 REQ 的缺口要有新 REQ 檔，或列入待寫清單。
5. 實測不得使用 `ommd instance` 操作常駐 pane；memory 測試一律加 `--project parity-test`，測完刪掉 `~/.claude/projects/parity-test`。
6. 不得讀取或傳送任何金鑰（~/.config/litellm-moda/master_key、~/.config/claude-oauth/*）。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`。
2. Edit 同檔：
   - 新增一列 `PARITY`：Source=`user`，Pending，High，Owner lead（指派 sa），說明欄註明「使用者 2026-12-05；見 handoff/PARITY-pm.md」。
   - 在 BOOT-1 說明欄末尾加「；2026-12-05 補充：對標 Claude Code 預設互動，見 handoff/PARITY-pm.md Scope 1」。
   - old_string 從 Read 輸出逐字複製。
2b. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/proposal-oh-my-moda.md`；Edit 同檔，在專案目標附近加入「產品原則：對標 Claude Code」一節（內容見上方產品原則）。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "Backlog: 登錄 PARITY、BOOT-1 補充預設互動；proposal 加入對標 Claude Code 原則（使用者 2026-12-05）" -- oh-my-moda/docs/requirements/backlog.md oh-my-moda/docs/requirements/proposal-oh-my-moda.md && git -C /home/ubuntu/Workspace/oh-my-moda log -1 --stat`，貼真實輸出。
4. Bash：`herdr agent prompt wD:pT "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/PARITY-pm.md（PARITY 已登錄：請指派 sa 做 Claude Code 對照盤點；BOOT-1 補充預設互動行為，請更新給 swe 的交接單）"`，貼回傳 JSON。

**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；完成後不用通知 coordinator。
