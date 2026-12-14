**Task ID:** PR-122-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #122（分支 `pr/pr-close-pr-superseded`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 7b92d36c4fb7298c03ce0e5024893848d7bac212
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-122/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-122/PR.diff | 50／20 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-122/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-122/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-122/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7b92d36c4fb7298c03ce0e5024893848d7bac212`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-122-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7b92d36c4fb7298c03ce0e5024893848d7bac212
**Review：** PASS

無需列出問題：pr_close.py 的 pr/* 關閉路徑在 check_own 與 close 中分別驗證 p 為 coordinator 自己的 pr/* PR（本帳號、非 fork、base main、head pr/<slug>）、--superseded-by 為本帳號另一分支、OPEN 或 MERGED 的 pr/* PR、分支不同；task PR 路徑維持 check_superseded。pr_lib.py approval() 僅在非核准模式且 review 已 PASS 時輸出「WAIT review PASS（核准與合併只在 platform 執行 pr-merge.sh 時判定，本掃描不核准）」，不再誤印「未核准」，四種 (use_review, verdict) 組合皆正確。chat 三處（settings.json allowlist、prompt.md、roles.md）僅追加 pr_merge.py --status 與修正 herdr agent prompt 規則為 wD:p12 *，Edit/Write/commit/push/gh auth 仍在 deny，且三處彼此一致。測試已同步：pr-flow-test.sh 預期字串、test_chat_tab.py allowlist 斷言、test_pr_lib.py 預期字串與實作一致，test_pr_close.py 新增 test_flow_pr_superseded 涵蓋取代者為 task PR／非本帳號／同分支三種 FAIL 與成功關閉一種。無憑證外洩（pr_lib.py:100 為既有誤判，非本 PR 引入）、無備份暫存檔、無衝突標記、無重複巢狀目錄、無無關改動，可合入 main。
