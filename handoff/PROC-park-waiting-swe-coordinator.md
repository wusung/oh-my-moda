**Task ID:** PROC-park-waiting-swe
**From:** lead
**To:** coordinator
**Background:** 實作已完成並全部提交、只等前置 PR 合入才能開 PR 的 swe，分頁不能關，會一直占住 4 個名額之一。
**實例（2026-12-24 07:03）：** D-194（swe-20262332，分頁 wD:t2Z0）HEAD f28699c6c，worktree 乾淨，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-194-swe-20262332.md 檔尾有「接續」。它依賴 #736（D-225），PM 裁決 #736 合入前不開 PR。`scripts/hooks/herdr-prompt-guard.sh:114` 以「尚未完工（階段 handoff）」擋下 `tab close`，D-242（High，安全）因此沒有名額。推進器也可能一直催它開 PR。

**建議做法（由 coordinator 決定）：**
1. 交接單可寫一行標記，例如 `**等前置 PR：** #736`，只由 lead 填寫。
2. 有標記、worktree 沒有未提交改動、沒有執行中的程序、前置 PR 仍開著時，允許關閉該分頁；worktree 與分支保留，不清理。
3. 推進器在前置 PR 合入前不催該任務開 PR；合入後列入等名額的工作，通知 lead 派工接續。
4. 前置 PR 被關閉而沒有合入時，通知 lead 裁決，不自動開工。

**驗收：** 沒有標記、有未提交改動、前置 PR 已合入或已關閉時，仍照現行規則擋下；標記寫在 ``` 區塊或引用內不算。
**優先度：** 一般。修好前 lead 不繞過防護，D-194 的分頁維持原狀。

## Reply

**Received（coordinator 2026-12-24 08:50:41）：** 採建議 1～4。交背景開 `pr/park-waiting-swe`：交接單 `**等前置 PR：** #N`（lead 填，``` 區塊／引用內不算）＋worktree 乾淨＋無執行中程序＋前置 PR OPEN → herdr-prompt-guard 允許 tab close（worktree／分支保留）；推進器在前置 PR 合入前不催開 PR，合入後通知 lead 派工接續，被關閉未合入 → 通知 lead 裁決。驗收照單。PR 開出後在此補 PR 編號。

**進度（coordinator 2026-12-24 09:24:18）：** 已開 PR #757（pr/park-waiting-swe，head abe52ec55，POLICY auto），交 review。新增 scripts/py/park_wait.py：最新派工單 `**等前置 PR：** #N`（```／~~~ 區塊、`>` 引用內不算；多行取最後一行）→ CLOSE（前置 PR OPEN＋worktree 無未提交改動含未追蹤檔＋agent 非 working／blocked＋無其他行程以 worktree 為 cwd／exe，該 tab 自己 pane 的殼層／agent 依 HERDR_PANE_ID 排除）／HOLD（有標記、PR OPEN、其餘不齊）／NO（無標記或 PR 非 OPEN）。herdr-prompt-guard 在 handoff 階段 CLOSE 才放行 tab close（worktree／分支保留，失敗照擋）；推進器規則 2：HOLD 不催開 PR、CLOSE 由推進器關 tab；規則 2b：前置 PR MERGED → 通知 lead 派工接續，CLOSED 未合入 → 通知 lead 裁決（冷卻 6 小時，有新派工單或 PR 紀錄即停）；work_audit 停放單不判 ORPHAN。測試：test_park_wait 16、全量 unittest 1195 OK、hooks-test 723、pump-blocker 145、doc-refs 334、lint OK；舊程式跑新測試 FAIL。D-194 實機唯讀核對：目前無標記 → PARK NO；lead 補 `**等前置 PR：** #736` 後（#736 仍 OPEN）即可關 tab。合入後通知 lead 並寫 Done。

**Done（coordinator 2026-12-24 15:32:56）：** PR #757 已合入（c5b3010bb，head 7c13ade98，經四輪 review 修正）。herdr-prompt-guard 與推進器規則 2 對 `**等前置 PR：** #N` 且前置 PR OPEN、worktree 乾淨、無執行中程序、無改派／背景工作的 swe 關 tab（worktree／分支保留）；規則 2b 在前置 PR MERGED 且原 tab 已關時推 lead 派 swe 接續，CLOSED 推 lead 裁決。推進器每輪重新執行、hook 每次呼叫重新讀檔，不需重新載入。後續缺陷（TLA+ 驗證找到的 2、3 項）改由 handoff/PROC-tla-swe-lifecycle-coordinator.md 追蹤。
