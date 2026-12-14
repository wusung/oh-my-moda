**Task ID:** SA-210-swe-implement
**From:** coordinator（轉達使用者裁決，2026-12-08）
**To:** swe-N（moda swe；**不派 swe-ommd**）
**Assignee:** 待派工（swe 上限 3 皆執行中：swe-1328 SA-203、swe-1330 SA-204、swe-1331 SA-200；依推進器規則 3 Redo 順序或 lead 明示派工，全域遞增 N 由 `next_n swe` 取號）
**Background:**
- 使用者 2026-12-08 原話：「的 layout 與 claude code 依然不一樣 優先安排這個。讓整體用戶體驗與 claude code 一致」→ PM 裁決（2026-12-08）：擴大為**整體互動 UX 對齊 Claude Code**（handoff/LAYOUT-CC-priority-pm.md Reply 區）。
- Backlog `SA-210`＝**Redo, High，2026-12-08 起排序第一**（backlog.md 首行列為最高優先；SA-210 驗收 FAIL：條件 #1, #2, #4, #5, #9，見 docs/acceptance/SA-210.md）。
- SA 已讀取並採用更新 REQ-207-interactive-layout.md（2026-12-08）：助手回應以「● 」開頭；輸入區方框視覺指示「> 」；工具標頭單行截斷（FR-207-13）；建議清單僅限輸入框內單則灰色 ghost text、不得印編號清單／「assistant」標籤／空回合（FR-207-07）。
- 驗收實測（qa 2026-12-07，部署 ommd @ 6444bde）FAIL：#1 啟動歡迎畫面未顯示、#2 對話區佈局（未見「> 」「● 」與空行分隔）、#4 底部列缺失（⏵⏵／shift+tab to cycle／esc to interrupt／N agents）、#5 工作中進度指示未顯示、#9 提示符「[<session>] > 」異常。
- 截圖證據（ommd 互動實拍，提示 `[SA-205-swe-ommd] >`）：`/home/ubuntu/Workspace/oh-my-moda/handoff/LAYOUT-CC-20261208.png`（本單落檔 commit 已含此截圖）。

**Scope:** 整體互動 UX 對齊 Claude Code（依 REQ-207-interactive-layout.md 全部 FR/AC，不得客製化）：
- FR-207-01 啟動歡迎畫面：╭─╮ 框，Welcome to Claude Code!／Current directory／Model
- FR-207-02 對話區：使用者「> 」、助手「● 」、空行分隔；FR-207-08 自動捲動到底部
- FR-207-03 輸入區：方框視覺指示（文字方塊感）、填滿終端可用寬度、提示符「> 」
- FR-207-04 底部列：`⏵⏵ (shift+tab to cycle) esc to interrupt N agents`（settings --permission-prompts auto）
- FR-207-05／06 工作中 `✻ Thinking… (<時間> · ↓ <n> k tokens)`；完成 `Completed in <時間>`（格式 `2m 5s`）
- FR-207-07 建議清單：僅輸入框內 ghost text 一則；**不得**自動重印編號清單、不得印獨立「assistant」標籤行、空回合不印；顯示時機對齊 REQ-046／REQ-198
- FR-207-09 提示符「[<session>] > 」；FR-207-10 不客製化原則；FR-207-11／12 思考狀態輸入框持續可編輯＋Enter/Esc/方向鍵行為；FR-207-13 工具標頭單行（≤80 字元或終端餘量）不折行

**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-<N>/oh-my-moda`（派工時從 main 建立 worktree；分支 `SA-210-swe-<N>`；<N> 由派工方以 `next_n swe` 取號）

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md`（以 main 上最新版為準，逐項 FR/AC）
2. Read `/home/ubuntu/Workspace/oh-my-moda/docs/acceptance/SA-210.md`（先修 FAIL 的 #1 #2 #4 #5 #9，再補其餘 ⏭ 項）
3. 定位實作：`rg -n "suggestions|Suggestion" oh-my-moda/crates/oh-my-moda-cli/src/main.rs`、互動渲染（spinner／狀態列／輸入框）相關檔案；主要改動點在 `oh-my-moda/crates/oh-my-moda-cli/src/main.rs` 及渲染層
4. `Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-<N>/oh-my-moda && cargo check --workspace`
5. 依 REQ-207 AC 以沙盒實測（pty／script(1) 驅動，參考 `oh-my-moda/tests/acceptance/`）對照截圖；逐項改到 PASS
6. `cargo test --workspace` 全綠；不得破壞 BOOT-1/BOOT-2 驗收基線
7. git add 自己改的檔案並 commit，訊息以 `SA-210:` 開頭
8. 寫 `handoff/SA-210-merge-platform.md`（分支、worktree、cargo check/test 輸出、驗收實測輸出貼齊證據）

**Notes:** 實作由 moda swe 執行，不派 swe-ommd；只改本 worktree、不改 backlog／changelog；不通知 platform（合併單走既有批次流程）；REQ-207 為唯一功能依據，發現規格矛盾或新缺口 → 回報 PM（範圍裁決）／lead（技術裁決），不自行擴張。部署後驗收以已部署執行檔沙盒實測截圖對照為準（qa），不得只看 cargo test。

**派工狀態（2026-12-08 16:44）：** swe 滿額（3/3 執行中），本單排隊待派；依推進器規則 3（有 Redo 時保留一個名額、依 backlog 順序取第一個未處理 Redo＝SA-210）或 lead 明示派工；不得超上限開 swe tab。
