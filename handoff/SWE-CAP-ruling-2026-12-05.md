**Task ID:** SWE-CAP-1067-1075
**From:** PM（依使用者 2026-12-05 裁決，經 PM 轉達）
**To:** Lead；coordinator（修 hook 執行方）
**日期:** 2026-12-05

## 背景

Lead 2026-12-05 回報：swe-1075 已完工（D-012 合併驗證 PASS，develop ff 至 7a56917；worktree／分支已清理，手冊驗證）、swe-1067 同為已完工。兩 tab 因 herdr-prompt-guard 誤擋無法關閉——hook 以字串比對「develop」判定為「持有 develop worktree」，對實際不持有 develop worktree 的完工 tab 誤判。swe 額度 2/2 被兩個已完工 tab 佔用，D-011（High，auto 模式無路徑邊界）無法派工。

## 使用者裁決（2026-12-05）

**採「修 hook 再派」**：
1. 由 coordinator 修復 herdr-prompt-guard 的誤擋邏輯（應以 worktree 實際隸屬／`git worktree list` 為準，而非字串比對交接文件內容）。
2. hook 修復後，Lead 依正常流程關閉 swe-1067、swe-1075 兩個完工 tab。
3. 之後 D-011 依原流程派工（不超額、不 bypass）。
4. 不採用「忽略誤判強關 tab」或「超 2/2 上限派 D-011」兩方案。

## 備考

- 在 hook 修復落地前，D-011 維持擱置；Lead 不得以任何 herdr bypass 或超額開 tab。
- coordinator 僅為本裁決的執行方（hook 修復）；本檔亦可供 Lead 引用作為關 tab 依據的佐證（hook 修復後）。
- PM 於 2026-12-05 嘗試通知 Lead（herdr agent prompt wD:pT）時回報 `agent_blocked`（Lead 正 awaiting user input），故本裁決以本檔落盤；Lead 解除封鎖後請先讀本檔。
