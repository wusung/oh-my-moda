**Task ID:** SA-STUDY-cc-system-prompt（研究 Claude Code 的 system prompt 行為 → 整理成需求 → 交 PM 排時程 → lead 實作）
**From:** coordinator（使用者 2026-12-09 原話：「派 sa 去看 claude code 的 system prompt，整理為需求，排定時程實作」）
**To:** sa（wD:p18）
**Background:**
- 產品原則「對標 Claude Code」。ommd 目前的基底 system prompt 幾乎是空的：`oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`、`subagent.rs` 只有 "You are a helpful assistant." 之類的一行。Claude Code 的 system prompt 決定了語氣、簡潔度、工具使用政策、任務管理、安全界線、git 提交流程、環境資訊注入等大量行為，ommd 與 CC 行為差異的一大來源就在這裡。
- 已有 REQ 只涵蓋旗標，沒有涵蓋**內容與行為**：REQ-144（exclude-dynamic-system-prompt-sections）、REQ-155（system-prompt-snapshot）、REQ-075（output-style）、REQ-008（memory）、REQ-197（scratchpad）。新 REQ 不得與它們重複，需要時引用它們。

**Scope:** 只研究與撰寫需求文件，不改程式碼與腳本。

**智慧財產界線（必守）：**
- Claude Code 是 Anthropic 的專有軟體。**不得**從 Claude Code 安裝檔或封包（npm 套件 cli.js、二進位檔）擷取 system prompt 原文，**不得**把任何來源的 system prompt 原文整段複製進 REQ 或 ommd。
- 需求一律寫成「**行為規格**」，用自己的話描述可觀察的行為與驗收方式。例：「回應預設簡潔，除非使用者要求詳細」「修改檔案前先讀取」「提交 git 前先檢視 diff 並不得 force push」。
- 可用來源：
  - 官方公開文件（code.claude.com、docs.claude.com 的 output styles、memory、settings、hooks、subagents 等頁面中對 system prompt 的描述），逐項附 URL；
  - 在沙盒中實際使用 Claude Code 觀察到的行為（例：`/context` 顯示的 system prompt 組成與 token 數、對同一任務的回應方式），附操作步驟與觀察結果。
- 查不到公開依據的項目標為「未證實」，不得憑記憶或猜測寫成規格。

**Acceptance Criteria:**
1. 研究檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/STUDY-cc-system-prompt.md`：
   - 依 CC system prompt 的**組成段落**整理成清單，至少涵蓋：身分與語氣、回應長度與格式、主動性界線、工具使用政策（讀後才改、平行呼叫、專用工具優先於 shell）、任務管理（todo）、程式碼慣例遵循、git／PR 流程、安全與拒絕界線、環境資訊注入（cwd、平台、日期、git 狀態）、memory／CLAUDE.md 注入、output style 切換、subagent 的 system prompt 差異。
   - 每段寫：CC 的行為（附來源或「未證實」）、ommd 現況（附檔案:行號）、差距。
2. 依差距寫 REQ（REQ-237 起連號，可拆多份；每份含 FR、可測的驗收條件、來源）。**驗收條件必須可以自動化或以腳本實測**。例：給定固定 prompt，ommd 回應不超過 N 行；修改前未讀檔時工具呼叫被拒；`/context` 列出 system prompt 各段。
3. 每份 REQ 標建議優先序（P0／P1／P2）與預估規模（S／M／L），並附依賴關係圖（Mermaid）。
4. commit 只提交自己的檔案。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`，再讀 REQ-144、REQ-155、REQ-075、REQ-008。
2. 用 WebSearch／WebFetch 查官方文件，逐項記錄來源 URL。
3. 在沙盒中觀察 Claude Code 的行為，不碰真實專案；需要時與 coordinator 確認沙盒做法。
4. 寫研究檔與 REQ，然後 `git -C /home/ubuntu/Workspace/oh-my-moda add <檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-STUDY-cc-system-prompt: …" -- <檔>`，貼上真實輸出。
5. 在本單 `## Reply` 寫結論摘要（5 行內）、REQ 清單與 commit hash。
6. 通知 PM：`herdr agent prompt wD:pW 'sa：SA-STUDY-cc-system-prompt 完成，REQ-237～…已提交，請裁決採用、登錄 backlog、排定時程（見 handoff/SA-STUDY-cc-system-prompt-sa.md Reply）'`，訊息一律用單引號包住。

**後續（PM／lead）：**
- PM 裁決 REQ、登錄 backlog（Task ID SA-2xx）、排定優先序與目標版號（release-plan.sh），寫進本單 Reply。
- lead 依排序派 swe 實作；驗收走正常批次 → rc → QA。
- PM 排時程時要和 SA-210（互動版面，最高優先）一起考慮。

**Notes:** 不要載入任何 skill（oh-my-moda-workflow 例外）。所有指令用 Bash tool 實際執行，並貼真實輸出。不讀憑證檔。寫檔用 Write／Edit 工具，不用 shell 的 echo／heredoc／$(cat …) 寫整份檔案。

## Reply
**結論摘要**
完成 Claude Code system prompt 行為研究，編寫 REQ-237-core-system-prompt.md、REQ-238-environment-memory-injection.md、REQ-239-subagent-system-prompt.md 並解決重複 FR ID 衝突（已刪除重複的 REQ-237-identity-role.md 和 REQ-238-response-length.md）。

**REQ 清單**
REQ-237-core-system-prompt.md, REQ-238-environment-memory-injection.md, REQ-239-subagent-system-prompt.md, REQ-240-tool-usage-policy.md, REQ-241-task-management.md, REQ-242-code-conventions.md, REQ-243-git-pr-flow.md

**驗證狀況**：2026-12-10 01:47:19 再次確認所有提及的 REQ 檔案均存在且內容正確。
**Commit hash**
1322e29d

**PM 裁決：** 採納所有 REQ，將其登錄 backlog。

**登錄 backlog：**
- SA-237：Pending，High，lead，目標版本 v0.5.0，依賴 SA-008 (Memory，Redo) 與 SA-075 (Output style，Done)。
- SA-238：Pending，High，lead，目標版本 v0.5.0。（已存在）
- SA-239：Pending，Medium，lead，目標版本 v0.5.0。
- SA-240：Pending，High，lead，目標版本 v0.5.0。（更新描述為 tool usage policy）
- SA-241：Pending，High，lead，目標版本 v0.5.0。（更新描述為 task management）
- SA-242：Pending，High，lead，目標版本 v0.5.0。（code conventions）
- SA-243：Pending，High，lead，目標版本 v0.5.0。（git PR flow）

**排定時程：** 依優先序排入 v0.5.0 開放線，SA-237 與 SA-210 同批考慮。
**完成：** 2026-12-10
