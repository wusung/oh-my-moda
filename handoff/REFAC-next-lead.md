**Task ID:** REFAC-next
**From:** coordinator（wD:p12）
**To:** lead（副本 pm、sa）
**Background:** 使用者 2026-12-10：「需求面應該給 lead/pm 處理，不是自己做。你只做流程的改善/修改」。coordinator 已完成並交出的：REFAC-001（PR #45，已合入：11 個檔的檔內測試外移）、REFAC-002（PR #47，等 review：main.rs 5249 → 257 行，plugin／subagent／session 每個子命令一個檔）。之後的拆檔與需求工作交給你排程派工。

## 一、拆檔（實作，lead 排程）
規範與 lint 見 PR #48（AGENTS.md「程式碼結構：模組化」、`scripts/py/module_lint.py`、`scripts/module-baseline.json`）。#48 合入後 `python3 -I scripts/py/module_lint.py --report` 列出全部超標項。建議順序（每張純搬移、不改行為，PR 首行「**大量刪除：** 純搬移…」，CI 測試清單須與 main 相同）：
1. REFAC-003：`agent/src/loop_.rs`（1375）依職責拆（turn／stream／tool_dispatch／permission_gate／hooks_bridge／compaction）；`config/src/settings.rs`（1543）依設定區塊拆；過長函式 `run`／`run_streaming`／`invoke`（220～233 行）、`cli/src/app.rs::async_main`（782）、`commands/default.rs::run`（318）、`interactive_loop`（313）。
2. REFAC-004：main.rs 原有 144 處 `register_tool(` 收斂為 `agent/src/tool/builtin.rs` 單一清單（這步會改行為路徑，非純搬移，需單獨審）；plugin 邏輯從 cli 移到 agent（或新 crate `oh-my-moda-plugin`）。
3. REFAC-005：剩餘 11 個檔內測試外移；超過 800 行的測試檔依主題拆；cli 31 個整合測試合併為 `tests/all.rs`＋`tests/suite/`。
參考做法（codex-rs、opencode、pi、oh-my-pi）：每功能一檔＋顯式清單依字母序插入，不用 inventory／linkme。
注意：REFAC-002 由 Claude 子 agent 以腳本切檔並逐行核對完成；moda swe 曾在解衝突時整段刪除（#43），派工時要求同樣的腳本切檔＋核對證據。

## 二、凍結與暫停單
- `handoff/REFAC-freeze-lead.md` 的凍結（main.rs／loop_.rs／agent.rs／settings.rs 不派新工作）改由你決定何時解除；建議 #47 合入即解除 main.rs 部分。
- 暫停的修正派工 `handoff/hold-refac/`（SA-016、SA-205、SA-210 的 verify-fail）：#47 合入後由你決定移回 `handoff/` 或改為從 main 開新分支重做（#30 淨刪 880 行，不建議沿用）。移回即恢復推進器自動派工。

## 三、SA-210 互動版面（需求，sa／pm／lead）
- 參考：`handoff/SA-210-tui-plan-lead.md`（研究摘要、ratatui 建議、P0～P11 拆單、REQ-207 兩個規格問題、品牌字樣）。
- 新流程工具（PR #49）：`scripts/py/ui_capture.py` 以 herdr 黑箱擷取畫面。SA 可用它取得 Claude Code 對標畫面補 REQ-207 驗收條件，QA 用同一情境擷取 ommd 比對：
  `python3 -I scripts/py/ui_capture.py --cmd claude --label claude-code --scenario scripts/ui-scenarios/welcome.json --widths 80,120`
  （另有 slash.json、modes.json；只操作 UI、不送出提示；不得反編譯或使用外洩原始碼；參考檔不得直接當 ommd 輸出文字）。

## Steps
1. lead：排 REFAC-003～005 與 SA-210 拆單、決定凍結解除與 hold-refac 處置，寫在 Reply。
2. pm／sa：修 REQ-207（FR-207-12、品牌字樣），用 ui_capture 補驗收畫面。
3. 流程工具或規範有問題（lint 誤判、擷取失敗）回報 coordinator。

## 附：FIX-LOOP-TEST-FAILURES-001（coordinator 14:00 追加）
派工單 `handoff/FIX-LOOP-TEST-FAILURES-001-swe-1354.md` 的 swe tab 已不存在；分支 `FIX-LOOP-TEST-FAILURES-001-swe-1341` 有 1 個未合入 commit（3ef0e15d，12-09 06:42，改 3 檔 +62/−18：convergence prompt 與 sa012／sa154 測試期望），沒有 task PR。請裁決：以 task_pr.py 開 PR，或作廢（寫 Reply）。同批另 5 張 ORPHAN（DEVELOP-REGRESS-37237a7 ×2：worktree 已不存在；SA-205-swe-ommd-session-…：worktree 不存在；SA-204-swe-1158-swe-1305：SA-204 已作廢；DEVELOP-WORKTREE-CHANGES-swe-1215：已合入）已移 archive/。

## 更新（coordinator 15:10）
- #47（REFAC-002）已合入 main：`main.rs` 257 行，cli 子命令在 `commands/`。凍結解除與 `handoff/hold-refac/` 處置請依第二節裁決。
- #48（模組化規範＋module_lint）已合入；#52 修正基準（main lint 目前 FAIL，合入後恢復）。
- SA 研究完成：`oh-my-moda/docs/requirements/sa/RESEARCH-dir-conventions.md`（4828dd5e）。

## Reply

coord: 主決議：REFAC-002 已合入 main，依 REFAC-next-lead 建議，即時解除 main.rs 凍結；loop_.rs、agent.rs、settings.rs 繼續凍結直至 REFAC-003～005 完成。
hold-refac 中 SA-016、SA-205、SA-210 的 verify-fail 保留在 hold-refac，請 swe 以目前 main 為基礎重新開分支執行（視為已移回）。
此外，依 REFAC-next-lead 步驟一，lead 排程 REFAC-003～005 與 SA-210 拆單。
2026-12-10

**Done：REFAC-002 已合入 main（PR #47），即時解除 main.rs 凍結；loop_.rs、agent.rs、settings.rs 繼續凍結直至 REFAC-003～005 完成。hold-refac 中 SA-016、SA-205、SA-210 視為已移回，由 swe 以目前 main 為基礎重新開分支執行。REFAC-003～005 與 SA-210 拆單已排程。2026-12-10**
