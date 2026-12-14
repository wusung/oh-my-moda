**Task ID:** PR-128-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #128（分支 `pr/pr-gc-auto`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 55c18f06fef0652541513cead53d59ecf9431978
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-128/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-128/PR.diff | 417／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-128/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-128/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-128/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `55c18f06fef0652541513cead53d59ecf9431978`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-128-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 55c18f06fef0652541513cead53d59ecf9431978
**Review：** PASS

判定摘要：改動達到 commit 宣稱目的。新增 scripts/py/pr_gc.py 實作推進器規則 16：（a）OPEN 且帶 review-fail 的 task PR，最後進展（退回單、最新派工／修正單 mtime、head commit 時間的最大值）達 PR_REJECT_STALE_SEC 預設 24 小時無進展且無 swe tab 在修 → 推 lead 重新裁決（作廢以 pr_close.py 關或提高優先搶佔名額），key 含 PR 與 head、同一 head 只推一次；達 2 倍門檻（48h）仍無進展 → 另推 coordinator【上報使用者】。（b）僅推進器背景程序、每 BRANCH_GC_SEC 預設 1 小時，刪 origin 上 MERGED 且遠端 head 在 origin/main、或 CLOSED 滿 BRANCH_GC_GRACE 預設 24 小時且無 OPEN PR、head 未變、本機 worktree 乾淨且無 pane 的任務分支（刪前再比對遠端 head），刪除後跑 wt-cleanup.sh --apply；pr/* 只列不刪（REPORT，交 coordinator），main/release/*/hotfix/*/batch-* 與非變更分支（backport/swe-ommd）不碰。pump.sh 已將 pr_gc.py pump 接入推進器 600 秒輪詢；pr_merge.py 合併後遠端分支刪除失敗（keep/fail）從靜默改為 patrol.log 記錄，殘留由規則 16 回收；pr_close.py 僅補充說明文字。三份 reference 檔（automation.md 規則 16、lifecycle.md §3.10／§7、scripts.md pr_gc.py 欄）已同步更新；新增 scripts/tests/test_pr_gc.py 覆稿 stale 推送（lead→coordinator、同一 head 只推一次、swe tab 在修／無 review-fail／非本帳號／新派工單即略過）、分支判定（MERGED/head 在 main DELETE；合併後又推新 commit KEEP；CLOSED 逾寬限 DELETE；關閉後遠端 head 變 KEEP；有 OPEN PR KEEP；無 PR KEEP；pr/* REPORT；main/release/backport KEEP）、plan 乾跑不刪、herdr pane 內不刪、BRANCH_GC_SEC 節流內不重跑 wt-cleanup。

覆核結果：未發現明顯正確性 bug（邏輯錯、錯誤被吞、引號/跳脫），未刪除既有行為，無無關改動，未繞過 hooks／git-guard／merge-guard／權限設定，無憑證或憑證路徑外洩，流程改動已同步更新 reference 檔，無備份／暫存檔，無衝突標記。pr_gc.py 依賴的 pr_lib 合約與呼叫一致；測試預期動作邏輯自洽。建議平台以 merge commit 合入 main。
