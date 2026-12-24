**Task ID:** PR-257-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #257（分支 `pr/plan-done-py`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ae138cbf53fd617102da1d88c6f47a58de4dee31
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-257/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-257/PR.diff | 65／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-257/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-257/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-257/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ae138cbf53fd617102da1d88c6f47a58de4dee31`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-257-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ae138cbf53fd617102da1d88c6f47a58de4dee31
**Review：** PASS

判定摘要：三檔改動（scripts/lib-release.sh 一行、scripts/py/plan_done.py 新增 39 行、scripts/tests/test_plan_done.py 新增 25 行）對應 commit ae138cbf / 7a5d5665 宣稱目的：將 lib-release.sh plan_review_done 的 awk 判定搬入 scripts/py/plan_done.py，並新增接受 `**規劃完成：<YYYY-MM-DD[ HH:MM[:SS]]>**` 語法；粗體內非日期文字（例如 `**規劃完成：尚未**`）不算完成；只看最後一個 `## Reply` 區，` ``` ` 區塊與 `>` 引用內的標記不計。逐案追蹤測試檔 10 組斷言與實作：MARK 正規式與 done() 的開頭錨定、`## Reply` 重置、圍柵切換、引用過濾、末尾 `**` 鎖定皆正確，10 組斷言預期結果皆可通過。兩呼叫端（release.sh:538、pump.sh:253）僅依賴退出碼（0＝完成、非 0＝跳過），與 awk 原行 `END{exit !ok}` 語義相等，無行為退步。checks.md 列出的備份／暫存檔、衝突標記、憑證外洩、資源類／策略路徑皆無；無需同步更新 reference 文件（release.md、automation.md 僅敘述「Reply 寫 `**規劃完成：**` 前 release.sh 不切該版 rc.1」規則，仍成立）。可交 platform 以 merge commit 併入 main。
