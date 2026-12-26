**Task ID:** PR-664-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #664（分支 `pr/prep-branch-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 48f44f20262e3521e2fa6f24eeaae9f110b3ecfa
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/PR.diff | 299／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-664/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `48f44f20262e3521e2fa6f24eeaae9f110b3ecfa`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-664-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 48f44f20262e3521e2fa6f24eeaae9f110b3ecfa
**Review：** PASS

摘要：以讀碼審查，未執行測試。上一輪退回的項目已修正：`prep_own` 計算 HEAD 可達、但 main 與出版線（release/*、hotfix/* 分支、v* tag）都不可達的 commit；0 個或 git 失敗時維持 prep，不判 wait。乾淨判斷已改為包含未追蹤檔。新增測試涵蓋「基底為 rc tag、0 個自有 commit、Reply 已寫 → prep」與 hook 端的 0 commit 拒絕，reference 的 wait 條件已同步。

第一輪退回的項目也已修正：hook 將 prep 納入備份放行並有專用拒絕訊息，pump.sh 每 600 秒推本人，完工後轉 wait 關 tab。task_pr.py 拒絕 `prep/*` 與含出版線 commit 的 task 分支，git 失敗即 Fail，fix 分支不受限。cargo-gate 的共用 target 提醒只印 stderr，寫入標記失敗不影響編譯，也沒有放寬原有的擋下條件。

觀察（不列為退回原因）：(1) prep 分支的 commit 若在 tab 關閉前就被出版線分支或 v* tag 收入，自有 commit 會變成 0，swe_facts 會改回 prep 並顯示「尚無自有 commit」；正常流程在 Reply 寫完後即關 tab，發生機會低。(2) lib-roles.sh 的 `preempt_pick` 只選 start／dev／handoff／fix，prep 與 seal 一樣不會被選為搶佔對象；原本判為 dev／handoff 的 prep 分支因此不再列入。

自動檢查的疑似憑證：test_pr_per_task.py:116 與 hooks-test.sh:755、756 不在本次 diff 的改動行；guards.md 的命中是憑證路徑名稱，diff 內沒有看到憑證值。
