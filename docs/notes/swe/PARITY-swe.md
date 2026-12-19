# PARITY-swe swe 筆記

## 2026-12-19 swe-20261812

**結果**：review agent FAIL，PR #376（head 672d0e564）未合併。驗收失敗原文：「狀態欄從 ❌/🟡/⚠️ 批次改為 ✅/🟡，卻未附任何新部署執行檔實測紀錄（無日期、無 deployed hash、無指令與輸出）」，且與既有 REQ 驗收測試紀錄直接矛盾（REQ-010：`--continue`/`--resume` 不存在，`unexpected argument`，exit 2，歷史未注入；REQ-012：`--print` 為必帶值旗標）。

**根因**：PARITY-claude-code.md 在未新增任何已部署執行檔實測紀錄的情況下，將 -c/--continue、-r/--resume、session 歷史回放、-p/--print 等列為 ✅/🟡，違反「以已部署執行檔實測為準」，並與 REQ-010（2026-12-07，deployed 3c27af4）及 REQ-012（2026-12-05，deployed 3c27af4）實測結果矛盾。

**教訓**：標記 ✅/🟡 前必須先補 deployed hash、指令與輸出的實測紀錄；與既有 REQ 實測矛盾的項目不得標對齊；PARITY 對照欄位以已部署執行檔實測為準，不以 backlog 或部署報告為準。
