**Task ID:** PR-69-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #69（分支 `pr/idle-swe-cwd`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 80cb352b7733c51b39f1372ac85ca51defeac115
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-69/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-69/PR.diff | 200／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-69/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-69/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-69/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `80cb352b7733c51b39f1372ac85ca51defeac115`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-69-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 80cb352b7733c51b39f1372ac85ca51defeac115
**Review：** PASS

摘要：11 個檔案 diff 已全部讀完，並與 checks.md 自動檢查、files.txt commit 清單及 repo 現有程式碼交叉核對。Commit 宣稱三件事，皆達成：(1) 規則 2 閒置 swe 以 pane cwd／foreground_cwd 作退路判定任務（swe_facts.py 新增 cwd_worktree／record_points_to、lib-roles.sh swe_facts 改傳 "$@"、pump.sh 規則 2 在 swe_facts 呼叫前取 pane cwd／foreground_cwd 傳入）；(2) unknown 不再推 triage（triage 無從處理），改以 1800 秒冷卻推【上報使用者】coordinator（$COORD_PANE＝wD:p12）；(3) 修 msg_for sa 反引號命令替換回歸（b701d9f3）與 event-watch.sh herdr_events SOC_PID unbound（set -u 下 socat 結束後 bash 會清 SOC／SOC_PID，改即時存本地變數，子 shell 寫入已關閉管道以 2>/dev/null 容忍 SIGPIPE）。三檔 reference（automation／roles／scripts）已同步更新；新增 coordinator-watch-test.sh 第 7 測、pump-blocker-test.sh B0 與 G 段、smoke-test.sh S3，並新增 scripts/tests/test_swe_facts.py（6 例：無 cwd→unknown、cwd 在工作樹外→unknown、cwd 且 PR 紀錄指向本 worktree／分支→wait、無 PR 紀錄→handoff 並提示 task_pr.py open、他人分支紀錄不誤判為 wait、CLI 位置參數傳 cwd），各案例預期皆與實作邏輯一致。未發現正確性 bug、未刪除既有行為、無無關改動、無繞過防護（hooks／git-guard／merge-guard／權限設定皆未碰觸）、無憑證外洩，流程改動已同步參考文件。可合入 main。
