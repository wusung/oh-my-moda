**Task ID:** PR-770-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #770（`pr/mainfix-flaky`，https://github.com/wusung/oh-my-moda/pull/770）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-770-review.md 的 Reply 區。
2. 要修：在原分支 `pr/mainfix-flaky` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 708625de28978d578c24b9e5ec4cc611a7bbf8bf）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `708625de28978d578c24b9e5ec4cc611a7bbf8bf`；handoff/PR-770-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-770-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-770-review.md）]
> 
> **Head：** 708625de28978d578c24b9e5ec4cc611a7bbf8bf
> **Review：** FAIL
> 
> - scripts/py/main_broken.py｜實作缺陷｜`fix_dispatch` 由新到舊逐張處理；main 不是紅的時，遇到沒有 `**偶發：**` 的單就直接 `return "MAINFIX SKIP … main 不是紅的"`，不再往下看。情境：較舊的單 A 有 `**偶發：**`，較新的單 B 沒有標記、尚無 PR 紀錄，main 剛好轉綠。每輪都停在 B（main 綠時此路徑也不查 `green_after`，不會判 B 已修；300 秒內則停在「已試過」），A 一直不派，直到 B 有修正合入／歸檔或滿 7 天。patrol.log 只有 B 的一行，A 沒有任何紀錄，與 PUMP-flaky-mainci-dispatch 要修的「main 綠就不派也沒 log」相同，也不符本 PR 寫入 automation.md 的「main 不是紅的也派」。舊碼在 main 綠時一律不派，提前返回無妨；加入標記後必須改。建議：沒有標記而因 main 不是紅的不派時，記下 skip 後繼續看下一張；「300 秒內已試過」的返回也不得擋住較舊的偶發單。補測試：新單無標記＋舊單有標記、main 綠 → 派舊單，且 300 秒內的下一輪不因新單節流而漏派。
> 
> 以上由讀碼得出；本 tab 只讀，未執行測試。其餘核對：標記解析、`--no-overflow` 名額判斷、main 紅時維持 CAP+1、已歸檔／修正分支已合入不再派、同一單只記一次 log，都與 commit 目的相符；reference 檔與 TRIAGE-procedure.md 已同步；未見無關改動、繞過防護或憑證外洩。現有 8 項新測試都只放一張單，沒有涵蓋上述情境。
> 
> 附註（不列為退回理由）：偶發單修正期間若 main 因別的原因變紅，`fix_dispatch` 會在該單返回，不會執行 `red_triage`，新的失敗不會由此寫 triage 單。這符合「有未修的 verify-fail 單就不另開」的現行規則，但偶發單不再因 main 綠過而結案，發生機會變高；修正時可一併考慮。

## Reply

**Received（coordinator 2026-12-24 14:54:51）：** 一項：main 不是紅的時，較新的無標記單提前返回，擋住較舊的偶發單；300 秒節流的返回也會擋。改為記下後繼續往下找偶發單，補多單測試。

**Done（coordinator 2026-12-24 14:54:51）：** 已重推 head e5709cff1（含合入 main 解 automation.md 衝突，雙方內容皆保留；POLICY auto，無衝突標記）。fix_dispatch：較新的單無標記且 main 非紅、已有 PR 紀錄、或 300 秒節流內 → 記為 hold 後繼續，只再找有 `**偶發：**` 的單；main 紅時遇 hold 即停（維持只處理最新一張未修的單）；有 hold 時仍不呼叫 red_triage（同舊碼提前返回）。automation.md 規則 10 補一句。新增 3 測試：新單無標記＋舊單偶發、main 綠 → 派舊單（--no-overflow），300 秒內下一輪新單節流不擋、新單 log 只一行；main 紅 → 只派新單；新單已有 PR 紀錄、main 綠 → 派舊單。舊程式 FAILED failures=2；test_main_broken* 36 OK、test_mem_gate／test_verifyfail_route／test_swe_tab_label OK、BASH-LINT OK、MODULE-LINT OK 977、doc-refs E2E PASS 334、pump-blocker E2E PASS 145。附註（偶發單修正期間 main 另因別的原因變紅不寫 triage 單）本輪未改，維持「有未修的 verify-fail 單就不另開」。
