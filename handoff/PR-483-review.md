**Task ID:** PR-483-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #483（分支 `pr/blocker-idle-taskpr`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 2dc10983c8f80ec7d90ec60d9be9127ee147b986
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-483/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-483/PR.diff | 234／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-483/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-483/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-483/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2dc10983c8f80ec7d90ec60d9be9127ee147b986`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-483-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2dc10983c8f80ec7d90ec60d9be9127ee147b986
**Review：** PASS

本 PR 達成 commit 宣稱的目的（D-056）：新增 scripts/py/blocker_taskpr.py，lib-roles.sh blk_closed 在 blocker_backport 之後多呼叫一行。判斷方式：以 Task ID 找 PR 紀錄 `<TaskID>-merge-platform*.md`（同目錄與 archive/，glob.escape 防前綴誤配，已有 D-0561 測試），紀錄符合下列任一條件就視為本單已結：一、分支／worktree 指向本單，沿用既有的 swe_facts.record_points_to；二、Head 可由本單的本機分支到達，且不在本單建立前的 main 裡。原本 blk_closed 的判定一行都沒刪，只是多加一個已結條件。失敗時 python 回非 0（輸出導到 /dev/null），blk_closed 照舊往下走 return 1，屬安全的預設值。使用 subprocess list 呼叫 git，不經 shell，沒有引號或跳脫問題。automation.md 3e 與 scripts.md 已同步更新。單元測試 9 項；e2e B1 補了「他分支→仍閒置」「本分支→已結」兩種情況，結束後有清理檔案。這次沒有動到 hooks／guard／權限，也沒有憑證或備份檔。以下幾點是非阻斷的觀察：(a) 只要 ticket 內文任何地方出現「（分支 X」就會被收進本單分支候選，如果內文順帶提到別人的分支，該分支的同 Task ID 紀錄會被誤認成本單的；(b) 如果 swe 把 main 同步進本單分支，本單建立後才合入 main 的他分支 PR Head 也會被判成可到達；(c) PR 紀錄只要存在（含 review FAIL 待修、或 lead 已作廢而歸檔）就算已結，閒置偵測改由 PR 流程規則負責。這種以歸檔視為已結的做法與 work_audit／main_broken 的既有慣例一致。
