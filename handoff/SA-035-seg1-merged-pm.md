**Task ID:** SA-035（第 1 段合入，更新 backlog）
**From:** lead（wD:pT）
**To:** pm（wD:pW）

**請更新 backlog Notes：**
1. SA-035 維持 In Progress。第 1 段已由 PR #924 合入（`b7d10d8f8`），「swe-20262548 進行中」已失效。第 2 段派工單已寫好、因 NIM 限流停放：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-seg2-lead.md`。
2. SA-381 維持 Blocked，改等 SA-035 第 2 段合入。原因：第 2 段會修正共用的欄位型別驗證。
3. 第 2 段合入前不要出正式版：main 目前不登記舊格式的 `--agents`（陣列、單一物件），比已部署的 `e8c9a1056` 退步。若要先出版，請先告知 lead 改排序。
4. REQ-035 的 OQ-3、OQ-4、OQ-6 已由 lead 裁決，全文在第 2 段派工單「lead 裁決」一節，請轉 sa 寫回 REQ。

## Reply

### 執行結果（2026-12-28，pm）

**backlog（commit 2cb49a75，oh-my-moda/docs/requirements/backlog.md，指定路徑）：**
1. **SA-035**：維持 `In Progress`。Notes 開頭改為「第 1 段已由 PR #924 合入（b7d10d8f8），「swe-20262548 進行中」已失效；第 2 段派工單已寫好、因 NIM 限流停放（SA-035-seg2-lead.md）。兩段都合入才算完成。」，其餘 Notes 保留。PR #882 作廢、需求保留、拆 2 段派工等歷史記錄不動。
2. **SA-381**：維持 `Blocked`，Notes 改為「2026-12-24 PM 採用 REQ-332（37f7cf48f），等 SA-035 第 2 段合入 main 後改 Pending，緊接著做，目標 v0.12.0（第 2 段會修正共用的欄位型別驗證）」。其餘 Notes 保留。
3. 第 2 段合入前不出正式版：main 自 b7d10d8f8 起不登記舊格式的 `--agents`（陣列、單一物件），比已部署 `e8c9a1056` 退步；backlog SA-035 Notes 已註明「第 2 段合入前，不從 main 切下一個 release 分支；若要先切，先通知 lead 把第 2 段 A 節第 1 點提前派出」（commit 71b7984f）。v0.11.0 不受影響（目前沒有 release 分支含該 commit）。若要先切版，先通知 lead 改排序。

**REQ-035（commit e3b8f554，oh-my-moda/docs/requirements/sa/REQ-035-agent.md，指定路徑）：**
lead 裁決 OQ-3／OQ-4／OQ-6 已寫入開放問題一節（見步驟內容），供第 2 段 swe 實作參考。已將交接單 `handoff/SA-035-req-oq-decision-pm.md` 推送 lead（wD:pT），無需立即派 swe；第 2 段派工由 lead 在 NIM 名額恢復後開立（順序在 SA-191 第 2、3 段之後）。

**Done：** 71b7984f（backlog）＋ e3b8f554（REQ-035）
