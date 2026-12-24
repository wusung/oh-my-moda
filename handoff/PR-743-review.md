**Task ID:** PR-743-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #743（分支 `pr/pump-close-busy-swe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f6b767f71776950da567ebd3dcc33c51e7ab08f8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/PR.diff | 573／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f6b767f71776950da567ebd3dcc33c51e7ab08f8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-743-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f6b767f71776950da567ebd3dcc33c51e7ab08f8
**Review：** PASS

前三輪退回的兩項缺陷在本 head 都已修正：SWE_TICKET_RE 第一組改為非貪婪，`D-180-backport-v0.10.0-rel-swe-20262296.md` 會取得 `rel-swe-20262296`，並補了 owner_of 與改派到未完成 rel-swe 派工單的測試；「Ran 2 shell commands」等摘要列不再算背景工作，較新的完成列會讓舊的「still running」列失效。

其餘核對結果：pump.sh 接線與結束碼（0 才清 done 檔並設 TABS_CHANGED）、改派判定、延後上限與重新起算、關閉失敗回 1，皆與 commit 宣稱相符；automation.md 與 scripts.md 已同步；未發現繞過防護、憑證外洩或無關改動。以上由讀程式碼推得，本 tab 只有唯讀工具，沒有執行測試；測試通過的數字只見於 coordinator 的回報。

不影響判定的建議：swe_close.py 檔頭 ② 仍寫畫面有「N shells」「N bashes」即算背景工作，與現行實作（須有 running，或位於底部狀態列「· N shells」）不符，下次改動此檔時一併更新。
