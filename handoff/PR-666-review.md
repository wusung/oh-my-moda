**Task ID:** PR-666-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #666（分支 `pr/regress-verdict-gate`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 9527c86627e4464da9dafe41c79ef06d40608961
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-666/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-666/PR.diff | 352／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-666/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-666/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-666/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9527c86627e4464da9dafe41c79ef06d40608961`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-666-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9527c86627e4464da9dafe41c79ef06d40608961
**Review：** PASS

摘要：完整 diff（352／4）已讀完，並對照 main 上的 `regress-acceptance.sh`、`release.sh` `promote_check` 與 reference。本審查為讀碼，沒有執行測試。

登錄機制達成 commit 宣稱的目的：`verdict` 只讀 main 上的登錄檔，只扣除 rc 與項目都相符者。報告最後一行的格式與 `regress-acceptance.sh:111` 的輸出一致；HOME-GUARD 中止行結尾是「其餘腳本未跑」，`fullmatch` 不符，原樣回傳而照擋。部分扣除時結尾不是「新出現：無）」，仍會 WAIT；腳本失敗時 `rt` 為空，同樣 WAIT。`add` 會核對 rc tag、報告新失敗清單、交接單、理由與 main 分支，且只 commit 登錄檔。

`regress_pin.py` 讀寫都改用 surrogateescape，無效位元組可保留，並有對應測試。最後一個 commit 已移除不穩定判定，diff 內沒有殘留程式。`release.md`、`scripts.md` 已同步，條件編號④與 `release.md` 正式版條件一致。未發現繞過防護、憑證外洩、備份檔或無關改動。

不擋合併的觀察，可另單處理：（一）有登錄扣除時，`do_promote` 的 rc 報告與給 lead 的通知仍寫「沒有新失敗」，沒有註明已登錄扣除的項目，稽核須回頭查登錄檔。（二）`--by` 省略時登錄者記為「-」，建議改為必填。（三）`add` 以工作目錄的登錄檔判斷重複，若該檔有未 commit 的列，會回 `WAIVE SKIP`，但 `verdict` 只讀 main 而不扣除；結果是照擋，不會誤放行。
