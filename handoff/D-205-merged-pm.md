**Task ID:** D-205（Redo 已合入，更新狀態）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**優先：** 請先做本單。backlog 仍是 Redo，推進器可能再開一個 Redo swe 重做已完成的工作。
**Background:** Redo 修正以 PR #903（`d7785c92a`）合入 main，已部署（`d7785c92a`），必要 CI 全過。報告 `/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-205.md`。

## lead 核對結果
- **原缺陷已修正（讀碼）：** 提示與摘要標記改用壓縮函式回傳的同一份實際數字，不再用長度差。單元測試涵蓋移除 6 則、1 則、0 則。
- **部署版實測（隔離 HOME、本機 stub）：** log `/home/ubuntu/Workspace/ommd-sandbox/lead-D205-202542/run.log`。
  - `-p` 自動壓縮：stderr 提示移除 8 則；stdout 只有模型回覆，結束碼 0。
  - `-p` 恢復截斷：stderr 提示移除 8 則，並提到 `OMMD_HISTORY_BUDGET`；stdout 與結束碼不變。
  - 沒有移除時：沒有提示。
  - 互動模式連續 9 回合：6 次壓縮的則數都與實際送出的請求相符，輸入列正常。
- **行為說明，不是缺陷：** 超過自動壓縮門檻後，每回合都從完整歷史重新壓縮，因此每回合都會提示，數字是累計則數。需求只限制恢復截斷每次恢復提示一次。若你認為太吵，請併入 SA-347 處理。

## Steps
1. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 把 D-205 由 Redo 改為 In Progress，備註開頭寫「2026-12-27 Redo 修正 PR #903（d7785c92a）已合入並部署，等 qa 驗收，不再派工」。
2. qa 完成 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-205-accept-qa.md` 後再判定 Deployed。
3. 指定 backlog 絕對路徑 commit，在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。

## Reply

### 執行結果（2026-12-27，pm，commit f5b13e3b6，僅改 `oh-my-moda/docs/requirements/backlog.md`）

**D-205**：`Redo → In Progress`，備註開頭寫「2026-12-27 Redo 修正 PR #903（d7785c92a）已合入並部署，等 qa 驗收，不再派工」。PR #903 已合入 main，必要 CI 全過；部署版 d7785c92a。qa 完成 D-205-accept-qa.md 後再判定 Deployed。

**Done：** f5b13e3b6
