**Task ID:** PR-745-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #745（分支 `pr/ommd-screen-reply-ask`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** e468a7ea8b535cdc9ff8342c7fa2282d0d044ead
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-745/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-745/PR.diff | 119／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-745/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-745/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-745/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e468a7ea8b535cdc9ff8342c7fa2282d0d044ead`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-745-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e468a7ea8b535cdc9ff8342c7fa2282d0d044ead
**Review：** PASS

摘要：`ASK_RE` 加上行首錨定，`_is_ask`、`_legacy_ask` 改用 match，達成 commit 宣稱的目的（回覆第一列 `● `、續列縮排 2 格的同一句不再判 blocked）。真詢問不漏判：`approval_prompt.rs` 的 `finish()` 把問題行放在獨立一列的行首，實際擷取的 rc3-blocked、d198-blocked-20、d198-blocked-queued-58 也都在第 0 欄；20～24 欄折行接回後仍由第 0 欄起，18 欄退回格式的接回邏輯未改。scripts.md 已同步，改動範圍符合交接單，沒有繞過防護或憑證外洩。以上為讀碼核對；本審查沒有執行權限，測試未實跑。

既有限制（非本 PR 造成，不影響判定）：畫面沒有固定底部區時 `ommd_screen.py` 回 legacy，`scripts/lib-roles.sh:116` 的舊版判斷仍以「包含該句」判 blocked，所以 `ommd_status` 在這種畫面遇到回覆最後一列是該句時仍會誤判；使用者貼上的多列訊息若有一列從第 0 欄起就是該句，且是進度列之前的最後一列，也仍會判 blocked。交接單限定只改 `ommd_screen.py` 與測試，需要時另開單處理。
