**Task ID:** PR-531-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #531（分支 `pr/main-broken-dedupe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 5c226377a6656eab3d43f6e4d2cabaa6c3947e5c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-531/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-531/PR.diff | 206／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-531/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-531/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-531/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5c226377a6656eab3d43f6e4d2cabaa6c3947e5c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-531-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5c226377a6656eab3d43f6e4d2cabaa6c3947e5c
**Review：** PASS

審查摘要：commit 訊息「略過 cargo test 的 main run 不算綠、MAIN-CI-fail triage 單依失敗簽章去重」與 diff 內容一致，無無關改動。
1. `scripts/py/main_broken.py` `main_state`：origin/main 已完成的 push run 由新到舊逐一檢查；success 但 `run_skipped` 判定為略過 cargo test（ci-result.sh `SKIPPED`）的 run 不算綠也不算紅、往更舊找；最近的 run 全部略過 → `unknown`；`run-verdict-<run>` 永久快取 `skip`/`pass`。
2. `run_green` 新增 `sha` 參數：有快取以快取為準（`skip` 回 False）；success 且給定 sha 時以 `run_skipped` 判定，避免把只改文件的 skip  run 當綠；`green_after` 改為先比 commit、再 merge-base、最後才呼叫 `run_green`，減少無必要的 GitHub 查詢。
3. `red_triage` 新增 `fail_sig`／`ticket_sig`：簽章＝排序後的失敗測試鍵（無 → ABORT 目標 → build → 失敗 job），寫新單時寫入 `.pump/main-red-sig-<sha12>`；未修的既有單簽章相同 → `MAINFIX SKIP <ID> 同一失敗已有 <單>`（另寫 `main-red-dup` 標記）、不同簽章 → 照開新單、任一邊無簽章 → 維持原「已有未結單則擋」行為，與 lifecycle.md §3.11 及 automation.md 規則 10 的 2026-12-20 補充一致。
4. 三份 reference 檔（automation.md 規則 10、lifecycle.md §3.11、scripts.md main_broken.py 列）已同步更新，與程式行為一致；`scripts/tests/test_main_broken.py` 補充 SkippedRun 與簽章去重（同一簽章不開新單／不同簽章照開）測試。
5. 未發現：正確性缺陷（邏輯錯、錯誤被吞、引號/跳脫）、刪除既有行為、繞過 hooks/git-guard/merge-guard/權限設定、憑證或憑證路徑外洩、備份/暫存檔、衝突標記。
