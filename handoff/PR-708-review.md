**Task ID:** PR-708-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #708（分支 `pr/pump-main-push`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 5338780a855223ec08efd3026320633519f59330
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/PR.diff | 438／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5338780a855223ec08efd3026320633519f59330`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-708-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5338780a855223ec08efd3026320633519f59330
**Review：** PASS

摘要：以靜態閱讀核對，未執行測試。前兩輪退回的問題都已修正：RETRY 內不論 sha 是否改變都不重跑 push-remote.sh；失敗通知以同一原因 key 每輪重送，由 pump.sh `push` 的冷卻去重，coordinator 忙碌時不會遺失；SKIP 訊息改帶固定的失敗時刻，`note()` 去重生效；通知文字的矛盾已改正，三者中的行為改動都有對應測試。只推 main、不 force、遠端領先不 pull／merge；推送仍走 push-remote.sh 一般模式，保留 pr-land 鎖、push_policy、gitleaks，PUSH OK／SKIP／FAIL 的判讀與該腳本輸出相符。automation.md、scripts.md 已同步，沒有無關改動、憑證或備份檔。

非阻擋觀察：失敗狀態只在 11b 執行當下 `n == 0` 或推送成功時清除。若人工推送成功後、下一次 11b 檢查前又有新 commit（規則 11 就在 11b 之前自動 commit），舊失敗狀態仍在，自動推送最久延後到 RETRY（1800 秒）到期，期間可能重送已過時的失敗通知；到期後自行恢復，也可再手動推送。日後可改為：狀態檔記錄的失敗 commit 已是 origin/main 的祖先時即清除。
