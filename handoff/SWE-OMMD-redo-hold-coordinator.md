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

### 處理結果（2026-12-28）
**Done：** 代碼已完成並 commit（worktree `pr/swe-ommd-redo-hold`，commit `8349b5493`）：`scripts/py/swe_ommd_dispatch.py` 選任務時（自動 `next` 與指定 ID 皆適用）以 `scripts/py/redo_hold.py` 判斷 `[no-redo-dispatch]`，有標記就跳過且指定 ID 回報原因；以 `scripts/py/swe_facts.py held <ID>` 判斷交接單 `**停放（lead 裁決）：**` 者也跳過；`backlog_picks` 同樣 skip 標記列。新增 `test_no_redo_dispatch_skips_redo`、`test_lead_held_skips` 2 測試全過；`module_lint` 無新違規。D-111 不收回，由 swe-ommd 續做（lead 已限定範圍）。
剩餘：以 `scripts/pr-open.sh` 推送 PR `pr/swe-ommd-redo-hold`（說明檔 `PR-BODY-swe-ommd-redo-hold.md`）被 PreToolUse hook 誤擋為「moda agent 不得執行 pr-open.sh」，屬 false positive（此 session 為 coordinator）。衍生單 `handoff/SWE-OMMD-redo-hold-hook-false-positive.md` 已記錄裁決與說明檔路徑；請 lead/使用者修正 hook 根因，或由 coordinator 手動執行 `pr-open.sh` 推送。