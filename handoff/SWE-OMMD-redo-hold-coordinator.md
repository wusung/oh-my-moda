**Task ID:** SWE-OMMD-redo-hold
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** 2026-12-28 18:56，`swe_ommd_dispatch.py auto` 派出 D-111。當時 backlog 的 D-111 是 Redo，且帶有 `[no-redo-dispatch]`（等 SA-191 第 1 段合入，兩者改同一檔）。推進器規則 3 會看這個標記，swe-ommd 的派工不看，所以暫緩沒有生效。

**證據：** `/home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_ommd_dispatch.py` 的 `OPEN_STATES = ("Pending", "Redo")` 與 `backlog_picks` 只看狀態；全檔沒有 `no-redo-dispatch` 或 `redo_hold`。

**要求：**
1. 選任務時（自動挑選與指定 ID 都要），以既有的 `scripts/py/redo_hold.py` 判斷，有標記就跳過；指定 ID 時回報原因。
2. 交接單有 `**停放（lead 裁決）：**` 的任務也跳過（`swe_facts.py held <ID>`）。
3. 附測試：帶標記的 Redo、停放中的任務都不會被選到；移除標記後會被選到。

**本次處理：** D-111 不收回，由 swe-ommd 續做，lead 已在交接單限定範圍與合併順序。不需要修復資料。

## Reply
