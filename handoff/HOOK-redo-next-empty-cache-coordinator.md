# HOOK-redo-next-empty-cache → coordinator

**Task ID:** HOOK-redo-next-empty-cache（流程工具缺陷，PR #908 未涵蓋的情況）
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**優先序：** 高。上限為 2 時，第 2 個 swe 就是最後一格，每次開分頁都會遇到；目前擋住 D-192 派工。

## 根因
`scripts/hooks/herdr-prompt-guard.sh` 的 `check_cap`：沒有待處理的 Redo 時，推進器寫入的快取是「時間＋空值」。hook 讀到後 `r` 為空，接著 `[ -z "$r" ] && r=$(redo_next)` 把空值當成沒有快取，於是重算。快取只在「有 Redo」時有效，而那時本來就會擋下。

## 證據（2026-12-28 11:07～11:09）
- `herdr tab create --label swe-20262545` 連續 3 次：`herdr-prompt-guard.sh: timed out; blocking because onFailure is "block"`（上限 10 秒）。
- 快取 `docs/coordination/.pump/redo-next.ts` 內容 `1798427296 `（空值），量測時不到 60 秒，仍有效。
- `bash -x` 計時：`redo_next` 單獨耗時 19.7 秒，回傳空值；hook 整體 rc=0（判定為放行）。
- 系統負載約 32（12 核），主要來自別的專案的匯入工作，lead 沒有處理。

## 建議修法
另設旗標記錄「快取有效」，只在快取不存在、過期或時間欄不是數字時才呼叫 `redo_next`：

```bash
r=""; hit=""
…
[ $((now - ts)) -le 300 ] 2>/dev/null && { r=$rn; hit=1; }
…
[ -z "$hit" ] && r=$(redo_next 2>/dev/null)
```

測試要涵蓋：快取有效且為空（不得呼叫 `redo_next`）、有效且有 Redo（擋下）、過期（重算）。

## 現況
lead 沒有繞過 hook，也沒有改腳本；等負載下降後重試。

## Reply
