**Task ID:** PR-803-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #803（分支 `pr/review-parallel3`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 9ea93cf22ac1c1a0e3764b74878e57475cea31b3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-02.diff | 972／1715 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9ea93cf22ac1c1a0e3764b74878e57475cea31b3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-803-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9ea93cf22ac1c1a0e3764b74878e57475cea31b3
**Review：** FAIL
- oh-my-moda/docs/bootstrap/regress-97f7a6dd2.md｜實作缺陷｜整檔刪除（921 行），與 commit 宣稱（review 分頁上限 3、依排隊數開）無關；工作區 main 版本仍存在（已核對）。
- handoff/PROC-review-parallel3-coordinator.md｜實作缺陷｜刪除本 PR 的派工單與 Reply 紀錄（驗收條件來源），與宣稱無關。
- handoff/RC-consent-gate-coordinator.md｜實作缺陷｜刪除 lead 裁決與 PR #801／#802 的 Reply 紀錄；工作區仍存在（已核對）。
- handoff/PR-800-review.md、handoff/PR-796-review-fail-coordinator.md、handoff/SA-181-6-swe-ommd.md、handoff/SA-181-7-swe-ommd.md、handoff/SA-317-swe-20262405.md、handoff/REGRESS-97f7a6dd2-triage.md、handoff/RELEASE-PLAN-v0.12.0-pm.md、handoff/D-283-arrow-keys-verify-fail.md、handoff/D-283-merge-platform.md｜實作缺陷｜diff 內整檔刪除或刪除既有 Reply 段，與宣稱無關；PR-800-review.md、PR-796-review-fail-coordinator.md、SA-181-6-swe-ommd.md 工作區仍存在（已核對）。
- handoff/SA-017-merge-platform.md｜實作缺陷｜PR 版本的 Head 為 be6258960…，內容回到舊版（刪除 verify-fail 修正說明與 e491639aa commit）；main 現況為 e491639aa…，合入會回退 SA-017 紀錄。
- handoff/PR-796-review.md、handoff/PR-797-review.md｜實作缺陷｜審查單的 Head 與判定內容被改寫為舊版本，與宣稱無關。

判定依據：diff 的刪除與回退呈現分支基底落後 main（推定，唯讀環境無 git，未以 merge-base 核對）；coordinator 應以 `git merge-base origin/main HEAD` 與 `git diff origin/main...HEAD --stat` 確認，merge 或 rebase 最新 main 後重推，並只保留本 PR 宣稱的 scripts／reference 改動。checks.md 列的 scripts/py/review_start.py:41、:45 命中為祕密掃描規則定義（regex），非外洩憑證；handoff/SA-303-swe-20262391.md:70 未核對。

未審範圍（誠實揭露）：PR.part-00.diff 第 501 行之後、PR.part-01.diff 第 201 行之後、PR.part-02.diff 全部（scripts/py 與 scripts/tests 的程式碼及測試）未逐行讀完，程式碼正確性未判定。本 FAIL 僅依上列刪除與回退項成立；修正 base 後需重新審查，屆時應讀完整 diff。
