**Task ID:** PR-312-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #312（分支 `pr/ci-fail-before-review`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 6884c4ec959f2d17c5dde303229279c3eff6ab68
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-312/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-312/PR.diff | 45／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-312/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-312/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-312/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6884c4ec959f2d17c5dde303229279c3eff6ab68`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-312-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6884c4ec959f2d17c5dde303229279c3eff6ab68
**Review：** PASS

判定摘要：PR #312（pr/ci-fail-before-review，head 6884c4ec959f2d17c5dde303229279c3eff6ab68）commit 為「pr_merge：task PR 無 review 判定但 CI 已紅 → 直接 CI FAIL 退回，不排 review」（2026-12-18 #307）。已全部讀完 PR.diff（5 檔、45 增／9 刪）並交叉核對三份參考檔（automation.md 規則 10b-pr、lifecycle.md §3 review、scripts.md pr-merge.sh 欄）與 scripts/py/pr_merge.py 實作：無 review 判定時以 CI 前置檢查攔截——run commit＝PR head 且 ci-result fail 且與 main 失敗不同 → ci_failed 寫 verify-fail（實作缺陷）、加 review-fail 標籤、結構化留言、PR REJECTED（run <id>），不排 review tab；CI PENDING、run 非本 head、或失敗與 main 相同 → 純 PR WAIT，不寫檔、不留言，review 與 CI 並行。ci_failed 與 self.out（self.say 拋 Exit）皆為 NoReturn，不會 fall-through 重印。scripts/tests/test_task_merge.py 新增 test_no_verdict_ci_failed_rejects_before_review 與 test_no_verdict_ci_pending_mismatch_or_main_broken_waits，分別覆蓋上述兩條路徑。未發現正確性缺陷（邏輯錯、錯誤被吞、引號／跳脫）、未刪除既有行為、未見無關改動、未繞過防護（hooks／git-guard／merge-guard／權限設定）、未見憑證或憑證路徑外洩、未見備份／暫存檔，流程改動已同步更新參考檔。
