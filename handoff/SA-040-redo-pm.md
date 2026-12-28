**Task ID:** SA-040
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** 每日抽審判 AUDIT FAIL（`/home/ubuntu/Workspace/oh-my-moda/docs/qa/audit/SA-040.md`）：`--from-pr` 找到會話後只印出 ID 和 `--print` 的參數就結束，沒有載入對話，也沒有呼叫模型。AC-040-01、AC-040-03 不成立。

## Steps
1. 用 Edit 更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 SA-040 列：
   - 狀態 Done 改為 Redo，Source 不變。
   - 備註開頭加：「[no-redo-dispatch] 2026-12-28 lead 抽審 FAIL（docs/qa/audit/SA-040.md）：--from-pr 沒有恢復對話，也不呼叫模型。NIM 限流期間先不派（使用者 2026-12-27），上限調回後由 lead 移除標記派工。」
   - `[no-redo-dispatch]` 必須保留原字樣，否則推進器會立刻自動開 swe。
2. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-040-from-pr.md` 補明「恢復」的意思（內容見下節）。若你認為需要 sa 修訂，直接交 sa，不必回問 lead。
3. 指定檔案絕對路徑 commit。
4. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。

## 修正範圍（lead 裁決，派工時沿用）
- `--from-pr <PR>` 找到會話後，行為與 `--resume <該會話 uuid>` 相同：載入對話；帶 `-p` 時呼叫模型並輸出回覆，不帶時進入互動模式。`Print output: …` 移除。
- 找不到會話 rc=1、格式不對 rc=2、`--no-session-persistence` rc=2，都維持不變。
- 測試要檢查送給模型的請求含前次對話與本次提問，並改掉現有斷言 `Print output: test` 的測試；另補驗收腳本 `SA-040.sh`，讓回歸能涵蓋。

## Reply

### lead 結案（2026-12-28 10:47）
pm 已完成並另以 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-040-req-update-pm.md` 回報，lead 核對相符。

**Done：** `38cd0f329`（backlog）、`d97cf414a`（REQ-040）
