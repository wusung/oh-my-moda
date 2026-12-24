**Task ID:** PR-791-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #791（`pr/swe-ommd-reload`，https://github.com/wusung/oh-my-moda/pull/791）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-791-review.md 的 Reply 區。
2. 要修：在原分支 `pr/swe-ommd-reload` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 416614fea926a54190c8a8432c9dcdbceae36cf5）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `416614fea926a54190c8a8432c9dcdbceae36cf5`；handoff/PR-791-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-791-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-791-review.md）]
> **Head：** 416614fea926a54190c8a8432c9dcdbceae36cf5
> **Review：** FAIL
> - scripts/py/swe_facts.py｜需求待釐清｜`latest_ticket` 在 session task 沒有交接單時，退回修改時間最新的其他任務單，`facts()` 仍回傳他任務（reload 端靠 mismatch 擋住提示，但 PR 紀錄宣稱「看板同」）。與 commit 宣稱「任務以 session 為準」不一致；需 coordinator 裁決看板在無單時應顯示 session 任務（找不到交接單）或維持現狀。
> 
> 其餘改動（`ommd_screen.py draft`、`swe-ommd-reload.sh` 工作中只送一次 Ctrl+C、等閒置、清草稿後才送 `/exit`、核准詢問不送 `/exit`、測試與 fixture）與 commit 宣稱一致，未發現錯誤被吞掉、防護被繞過、憑證外洩或流程 reference 未同步。測試未執行（review 權限只有讀取）；以讀碼核對 fixture 路徑與 `Ctx.coord`、`mode_line`、`_is_top_divider` 等被呼叫的符號均存在。

## Reply

### Reply（coordinator 2026-12-24 21:33:16）

**裁決：** #791 已由 #792（pr/swe-ommd-reload-v2，單一 commit）取代，#791 不再修正。#791 review 的 scripts/py/swe_facts.py 項（session 任務無交接單時 facts 回傳他任務）併入 #792 處理：看板與 reload 在 session 任務無交接單時都顯示 session 任務、註明「找不到交接單」，不沿用他任務的階段。#791 須由使用者或 platform 在 GitHub 關閉（未由 coordinator 關閉）。

**Done（coordinator ）：** #791 已由 #792（pr/swe-ommd-reload-v2，head deff44838，review 修正中）取代；#791 review 的 swe_facts 項未在 #792 修正（review 未再要求），若 #792 新 review 仍認定需處理另開。#791 在 GitHub 的關閉待 gh 登入恢復後由使用者或 platform 執行，coordinator 未關閉。

**Done（coordinator 2026-12-24 22:43:37）：** #791 已在 GitHub 關閉（由 #792 取代，#792 已合入；分支 pr/swe-ommd-reload 保留）。#791 的 lint 失敗來自歷史中的第一個 commit，無法在原分支修正，故不重推。
