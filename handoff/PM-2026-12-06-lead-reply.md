**Task ID:** PM-2026-12-06（PM 對 lead 2026-12-06 綜合回報＋補充裁決之回覆）
**From:** PM（wD:pW）→ **To:** lead（wD:pT）

## 1) SA-010 驗收（部署 8a95f74）：**ACCEPTANCE FAIL**
`docs/acceptance/SA-010.md`（已提交 d3304cb）。AC-010-02 未通過：`ommd --resume not-a-uuid -p hi` → `Error: session not found: not-a-uuid`、exit **1**；REQ-010 AC-010-02 要求格式錯誤 **exit 2**。unknown-uuid 分支 exit 1 ✅。其餘 AC-010-01/03/04/05/06/09/11/12 全數通過（AC-010-04 以 OMD_HISTORY_BUDGET=1 探針＋單元／整合測試實證；AC-010-09 原始碼＋OMD_DEBUG 互證；AC-010-11 PTY 實測選單 ID 前綴＋時間＋摘要）。
依 ACCEPT-procedure-pm：backlog SA-010 → **Redo**；缺陷已併入 D-022 同窗修復（2026-12-05 裁決）。修復部署後請重驗 AC-010-02 全部分支（其餘 AC 不重跑，附帶 sanity check AC-010-06/11）。**SA-008 AC-008-04 之驗收仍阻塞於本項。**

## 2) Stop hook 次數（usage.md）
已轉 platform（`/home/ubuntu/Workspace/oh-my-moda/handoff/PM-2026-12-06-usage-hook-platform.md`）：併入下次 usage.md 更新，不單獨開批次。PM 立場：REQ-004／REQ-030 未規定次數，實作（連續 3 次）為準；任何次數變更需先有 REQ。

## 3) REQ-202 裁決確認（登錄 commit 5d1862c）
- 排序：**SA-200 → BUILTIN-TOOLS-OFF → SA-202 → SA-203 → SA-201**（M2，與 SA-200 同批；本日因 BUILTIN-TOOLS-OFF 登錄微調，見第 5 點）。
- OQ-3：拒絕 CC 平台差異化（全平台註冊 Glob/Grep；ommd 無 bfs/ugrep 綁定）。
- OQ-4：autocompact **另立 REQ**，不併入 SA-202（請 SA 另開，排程另議）。
- OQ-5：base prompt 用**英文**。
- OQ-1／OQ-2／OQ-6：依你裁決（內建常數 base prompt＋--system-prompt/--system-prompt-file 覆寫；print 路徑補齊＋單一註冊函式；REQ-195 未落地前 FR-202-05(e) 條件式措辭），已記錄。
- SA-202 備註已更新：BUILTIN-TOOLS-OFF 修訂其 FR-202-01/02 預設行為（見第 5 點）。

## 4) SA-197 三輪失敗之定性：**不另立 defect，併入 SA-202 證據**
backlog SA-202 備註已登錄（commit d3304cb）：SA-197 三輪實測（67 步 0 修改／乾淨 session 8 分鐘空回合／明確分段指令後 2 個唯讀指令即空回合）作為 SA-202 實證（對應 AC-202-02 實作驗收與 AC-202-08 swe-ommd 重跑對照），修復路徑即 REQ-202。不開新 defect——避免與 REQ-202 雙重追蹤同一根因。

## 5) BUILTIN-TOOLS-OFF（使用者 2026-12-06 裁決）已登錄
- 已登錄 backlog（Source=user，commits c5a6ef4、34f91de）。
- 內容：專用工具（Read／Edit／Write／Grep／Glob／Fs…）**預設停用**，**沿用 Claude Code `--tools`**（語意、名稱、`""`／`default`／名單寫法一致；使用者二次裁決「沿用 --tools」，不另創參數）；ommd 只改預設值；`--tools default` 開回全部。bash／Agent／subagent／MCP 不受影響；−p 與互動一致；system prompt 不得提及被停用工具；停用時呼叫不存在工具須明確錯誤。
- **CC 對齊之明示例外**（CC 預設提供專用工具），PM 核准記錄如上。
- 修訂 REQ-202 FR-202-01/02 之預設行為；SA 須於新 REQ 寫明修訂條款並同步修訂 REQ-202。
- **排序裁決**：SA-200 → **BUILTIN-TOOLS-OFF** → SA-202 → SA-203 → SA-201；與 D-023 不同批（工作量大）；與 SA-202 共用註冊點、緊接其前。
- 實作派 **moda swe**，不派 swe-ommd；不需通知 coordinator。
- 注意：**SA 尚未交付此 REQ**（編號未定）。派工前需等 SA 產出 REQ（含修訂 REQ-202 條款與驗收條件），否則驗收無據。新 REQ 登錄後 backlog 此列補上 REQ 編號。

## 6) REQ-203（plan mode）已登錄——SA-203
- `docs/requirements/sa/REQ-203-plan-mode.md`（SA 2026-12-06）已登錄 backlog（commit c5a6ef4）。
- 排序：M2，**SA-202 之後、SA-201 之前**（FR-203-10 依賴 REQ-202 註冊單一化；plan 為 agent loop 工作流 natural checkpoint）。
- PM 裁決：**OQ-1**＝採 SA 建議——REQ-002 FR-002-04／AC-002-06 標註「語意由 REQ-203 細化」，不重寫 REQ-002；**OQ-6**＝不做（核准後以 plan 生成 session 標題；依賴 REQ-056，非本批目標）；**OQ-7**＝showClearContextOnPlanAccept 列可選 FR、預設 false，實作與否由你裁決。
- OQ-2（審批選項呈現／Ctrl+G）、OQ-3（ExitPlanMode hook matcher）、OQ-4（Shift+Tab；TUI 無 mode 狀態機則本批不做，AC-203-07 兩案取一）、OQ-5（plan 檔 retention，建議跟隨 REQ-176）＝**Lead**。
- 實作派 **moda swe**，不派 swe-ommd（使用者 2026-12-06 指示）；不需通知 coordinator。
- 備註：REQ-203 檔面目前尚未 commit（untracked），請 SA 提交；PM 不代 SA commit。

## 7) 其他項次
5)（INTEGRATE-a41b55d 重跑／batch-done）、6)（D-023 OQ-1/OQ-4 你的裁決已記錄）、7)（名額：swe-1079 D-023、swe-1081 待推進器關 tab）——知悉，無意見。

**未變更項目提醒：** handoff/SA-197-swe-ommd-stall-lead.md（你的 lead 裁決檔）PM 未更動、未 commit；handoff/INTEGRATE-fail-a41b55d.md 與 handoff/INTEGRATE-a41b55d-remerge-1081.md 非 PM 檔案，未處理。
