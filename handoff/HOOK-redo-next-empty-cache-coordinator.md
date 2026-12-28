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

1. **根因確認：** `scripts/hooks/herdr-prompt-guard.sh` `check_cap` 中，推進器寫入的快取「時間＋空值」（沒有待處理 Redo 時）被 hook 讀到後 `r` 為空，接著 `[ -z "$r" ] && r=$(redo_next)` 把空值當成「無快取」而重算 `redo_next`（單獨耗時 19.7 s > hook 10 s 上限），造成 `herdr tab create` 連續逾時擋下，擋住 D-192 派工。

2. **修法：** 新增 `hit` 旗標。只在快取不存在、過期或時間欄不是數字時才呼叫 `redo_next`；快取有效（無論 rn 為空值或有 Redo）時直接使用，不重算。

3. **測試：** `scripts/tests/hooks-test.sh` 補 3 組測試（快取有效且為空→不呼叫 redo_next 允許；快取有效且有 Redo SA-77→擋下最後一格；快取過期→重算允許）。herdr-prompt-guard 143／0／0 全部通過；未修改的 `unexecuted-cmd-guard` 效能閾值失敗 2 項與此次修改無關。

4. **PR #917：** https://github.com/wusung/oh-my-moda/pull/917（head afb8d752044473ca02643661703f88674e8271d3），CI 待跑，review 待推進器規則 10b-pr 開 tab。合併後需再重啟 watch-files.sh（若 watch-files.sh 也載入此 hook 邏輯，不過此 hook 是 PreToolUse，每次呼叫都讀最新檔，不需重啟常駐程序）。

**Done：** PR #917 https://github.com/wusung/oh-my-moda/pull/917 afb8d752044473ca02643661703f88674e8271d3（herdr-prompt-guard 快取空值不再重算 redo_next，已提交 PR，CI 與 review 進行中）
