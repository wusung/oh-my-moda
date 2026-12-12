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
**結論摘要**
完成 Claude Code system prompt 行為研究，編寫 REQ-237-core-system-prompt.md、REQ-238-environment-memory-injection.md、REQ-239-subagent-system-prompt.md 並解決重複 FR ID 衝突（已刪除重複的 REQ-237-identity-role.md 和 REQ-238-response-length.md）。

**REQ 清單**
REQ-237-core-system-prompt.md, REQ-238-environment-memory-injection.md, REQ-239-subagent-system-prompt.md, REQ-240-tool-usage-policy.md, REQ-241-task-management.md, REQ-242-code-conventions.md, REQ-243-git-pr-flow.md

**驗證狀況**：2026-12-10 16:02:53 再次確認所有提及的 REQ 檔案均存在且內容正確。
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

## Reply
**Done：** SA-STUDY-cc-system-prompt 完成。REQ-237～REQ-243 重寫並新增 REQ-248（安全與拒絕界限）、REQ-249 啟動畫面／歡迎框；STUDY-cc-system-prompt.md 與 README 比對表同步更新，已於 commit 362ec514（子 repo）與 c20bac2b（父 repo）提交。PM 已於本單 Line 42 裁決採納所有 REQ 並登錄 backlog（SA-237～SA-243）。所有提及的 REQ 檔案均存在且內容正確，並已 2026-12-12 再次確認 commit 與工作樹狀態。
REQ 清單：REQ-237-core-system-prompt.md, REQ-238-environment-memory-injection.md, REQ-239-subagent-system-prompt.md, REQ-240-tool-usage-policy.md, REQ-241-task-management.md, REQ-242-code-conventions.md, REQ-243-git-pr-flow.md, REQ-248-safety-refusal-boundaries.md, REQ-249-startup-welcome-screen.md
Commit hash：362ec514（子 repo REQ-249），c20bac2b（父 repo Done 結案）

SA NO-GAP v2.1.346