**Task ID:** PR-124-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #124（分支 `pr/pump-maintree-triage`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 0b172a28b26b61419fca0ecfc900bf1966993aea
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-124/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-124/PR.diff | 5／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-124/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-124/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-124/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0b172a28b26b61419fca0ecfc900bf1966993aea`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-124-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0b172a28b26b61419fca0ecfc900bf1966993aea
**Review：** PASS

判定摘要：本 PR 將 scripts/pump.sh 規則 7d（main 非批次變動）與規則 8（主 working tree 未提交程式碼）的兩個 push 派單名稱，由 `lead-maindirect-*` / `lead-maintree-*` 改為 `triage-maindirect-*` / `triage-maintree-*`；頻道維持 `$TRIAGE`、TTL 不變（86400／1800）。訊息內文補充「不得在主 tree commit 這些改動（git-guard 擋；2026-12-14 9fdbd920 被直接 commit 推上 main 致 CI 紅燈），程式碼只經 task PR 合入」，註解補充 triage 收件與 2026-12-14 改名原因（名稱寫 lead 卻送 triage，誤導收件判斷）。scripts/tests/pump-blocker-test.sh 新增 Q10，驗證派單名稱與收件人一致且不再有 `lead-main*`。

核對：commit 訊息與 diff 一致；與 roles.md triage 收件範圍（主 tree 未提交程式碼、main 非批次變動）一致；repo 中除本 PR 外無剩餘 `lead-maindirect`／`lead-maintree` 參考（handoff/MAIN-DIRECT-9fdbd92-cifail-triage.md 為歷史紀錄，不在此 PR 範圍）；無衝突標記、無備份／暫存檔、無憑證外洩、未碰資源／策略面路徑 scripts/py/pr_policy.py，PASS 後由 platform 以 pr-merge.sh 合併，符合交接單背景。Q10 與 pump.sh 實際內容可對上，無誤。
