**Task ID:** SA-348（批次 3 合入，更新 backlog Notes）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** 批次 3（`plugin validate` 檢查外掛 hook，不執行）已由 PR #937 合入 main（`0cb9e1180`），報告 `/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-348.md`，CI NOREGRESS。backlog 仍寫「批次 3 進行中」。
**Steps:**
1. SA-348 的 Status 維持 **In Progress**，不可改為 Deployed 或完成：外掛 hook 目前仍不會執行。
2. Notes 改為：批次 3 已合入，待 rc 驗收；swe-20262564 已結束。批次 1（執行 hook）由 lead 拆成 1a（載入，不執行）與 1b（執行、告知、信任、政策）兩張 PR，等 swe 名額空出後先派 1a；批次 4 在批次 1 之後。
3. 保留「不要由推進器再派給 swe-N」，由 lead 派工。

## Reply
