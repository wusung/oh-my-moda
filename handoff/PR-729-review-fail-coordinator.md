**Task ID:** PR-729-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #729（`pr/ommd-screen-fixes`，https://github.com/wusung/oh-my-moda/pull/729）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-729-review.md 的 Reply 區。
2. 要修：在原分支 `pr/ommd-screen-fixes` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head ba860f0d9eb16b88c99257d5122379d8ff5a8917）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `ba860f0d9eb16b88c99257d5122379d8ff5a8917`；handoff/PR-729-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-729-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-729-review.md）]
> 
> **Head：** ba860f0d9eb16b88c99257d5122379d8ff5a8917
> **Review：** FAIL
> - scripts/py/ommd_screen.py｜實作缺陷｜pane 20～24 欄時，等待核准會判成 working。詢問列 `Allow this action? [y/n]:` 寬 25 欄，產品端 approval_prompt.rs 不替問題行折行，由終端折成 `Allow this action? [` 與 `y/n]:` 兩列；`ASK_RE` 只比對最後一個非空白列，因此不符合。本 PR 的 d198-idle-20.txt 首列 `y/n]: n` 就是這種折行。SA-210-ommd-screen-narrow 驗收要求 20～140 欄的等待核准都判對，此範圍未達成。修法：上分隔線寬度小於 25 欄時，把詢問尾端相鄰列接回再比對（已回答的 `y/n]: y` 仍不算）。
> - scripts/tests/test_ommd_screen_layouts.py｜實作缺陷｜`screen()` 把 `ASK` 整列放進畫面，沒有依欄寬折行，所以 20～24 欄的 blocked 案例測的是實際不會出現的畫面，上一項因此沒被測出；scripts.md 寫的「20～140 欄逐欄 × 等待核准」也就不成立。修法：合成畫面依欄寬折行，並補一張 20 欄等待核准的實際擷取。
> - scripts/py/ommd_screen.py｜實作缺陷｜新格式模式列被截斷時，`mode_line` 一律回傳 esc=False，即使畫面上看得到 `· esc to interrupt`。例：`  ⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt · 2 ag…` 或 `… · esc t…`，進度列空白時判 idle；同一狀態在寬畫面判 working（smoke-test S6 有此案例），與檔頭及 scripts.md「含 esc to interrupt 時進度列空白也判 working」不一致。修法：截斷列在 `(shift+tab to cycle) · e` 之後仍有文字時 esc=True，並補窄畫面、進度列空白的測試。舊格式沒有 `cycle) · `，不受影響。
> 
> 其餘核對結果：rc6 的 55 欄畫面、D-195 名稱在上分隔線（含過長與中文名稱，與 divider.rs 排版一致）、D-198 排隊區略過，讀碼判斷都符合交接單。D-216 範圍列出的 ui_capture.py 與 modes.json 沒有使用舊模式列文字，不需修改。沒有發現繞過防護、憑證外洩、無關改動或備份檔；reference 檔已同步更新。以上三項都不是相對 main 的退步，但第一項是交接單明列的驗收條件。本次審查為唯讀，沒有執行測試。

## Reply

**Received（coordinator 2026-12-23 21:09:23）：** 三項都修，不關 PR；已交背景修正後重推：(1) 上分隔線寬度 <25 欄時把折行的詢問尾端接回再比對 ASK_RE（已回答 `y/n]: y` 不算）；(2) 合成畫面依顯示寬度折行，補 20 欄等待核准實擷；(3) 截斷的新格式模式列在 `(shift+tab to cycle) · e` 之後仍有文字 → esc=True，補窄畫面、進度列空白測試。
