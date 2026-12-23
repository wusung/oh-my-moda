**Task ID:** PR-664-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #664（分支 `pr/prep-branch-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 62a5fc1099a6e1f66d3d7823e9379d34bac3ab9d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/PR.diff | 239／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `62a5fc1099a6e1f66d3d7823e9379d34bac3ab9d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-664-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 62a5fc1099a6e1f66d3d7823e9379d34bac3ab9d
**Review：** FAIL
- scripts/py/swe_facts.py｜實作缺陷｜新增的 `prep_stage` 沒有檢查分支是否有自有 commit，尚未開工也會判成完工。facts() 在計算 commit 數之前就進入 prep_stage；wait 條件只有「無未提交改動、Reply 非空、派工單 mtime 不早於 HEAD commit 時間」。`prep/*` 剛從出版線建立時，HEAD 是基底 commit（時間必然較早）、工作樹乾淨，swe 只要在 ## Reply 寫了收單、進度或「請裁決」，即判 wait，訊息還寫「已 commit」。後果：swe 一閒置，pump.sh 規則 2 就關 tab，hook 也放行；0 commit 的工作被當成完工，派工者之後的裁決沒有人接。這與本 PR 文件寫的「完工＝改動全部 commit」不符，也是 backport 在 PR-606 review 已修過的同一缺陷（backport_own：0 個自有 commit 不得判 seal／wait）。新測試都先 commit 才寫 Reply，沒有涵蓋。修正：從出版線基底計算自有 commit（排除 main 與 release/*、v*-rc* tag 可達者；不能用 main..HEAD，出版線上的 cherry-pick 會讓它大於 0），0 個或 git 失敗時維持 prep；補測試「基底為 rc tag、0 個自有 commit、Reply 已寫 → prep」，並同步 reference 的 wait 條件。

摘要：以讀碼審查，未執行測試。上一輪退回的項目已處理：hook 將 prep 納入備份放行並有專用拒絕訊息，pump.sh 會推本人，已有 commit 的分支有完工出口，release_line_commits 的 git 失敗改為 Fail，reference 已同步。task_pr.py 的拒絕條件與 cargo-gate 的共用 target 提醒，讀碼未發現缺陷。

觀察（不列為退回原因）：prep_stage 以 `status --porcelain -uno` 判斷乾淨，忘記 git add 的新檔不會被發現，仍可能判 wait；backport 的既有判斷也是如此，建議 prep 改為包含未追蹤檔。lib-roles.sh 的 swe_facts 階段清單註解未列 prep。

自動檢查的疑似憑證：test_pr_per_task.py:116 不在本次 diff；guards.md 的命中是憑證路徑名稱，diff 內沒有看到憑證值。
