**Task ID:** PR-770-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #770（分支 `pr/mainfix-flaky`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 708625de28978d578c24b9e5ec4cc611a7bbf8bf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/PR.diff | 187／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `708625de28978d578c24b9e5ec4cc611a7bbf8bf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-770-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 708625de28978d578c24b9e5ec4cc611a7bbf8bf
**Review：** FAIL

- scripts/py/main_broken.py｜實作缺陷｜`fix_dispatch` 由新到舊逐張處理；main 不是紅的時，遇到沒有 `**偶發：**` 的單就直接 `return "MAINFIX SKIP … main 不是紅的"`，不再往下看。情境：較舊的單 A 有 `**偶發：**`，較新的單 B 沒有標記、尚無 PR 紀錄，main 剛好轉綠。每輪都停在 B（main 綠時此路徑也不查 `green_after`，不會判 B 已修；300 秒內則停在「已試過」），A 一直不派，直到 B 有修正合入／歸檔或滿 7 天。patrol.log 只有 B 的一行，A 沒有任何紀錄，與 PUMP-flaky-mainci-dispatch 要修的「main 綠就不派也沒 log」相同，也不符本 PR 寫入 automation.md 的「main 不是紅的也派」。舊碼在 main 綠時一律不派，提前返回無妨；加入標記後必須改。建議：沒有標記而因 main 不是紅的不派時，記下 skip 後繼續看下一張；「300 秒內已試過」的返回也不得擋住較舊的偶發單。補測試：新單無標記＋舊單有標記、main 綠 → 派舊單，且 300 秒內的下一輪不因新單節流而漏派。

以上由讀碼得出；本 tab 只讀，未執行測試。其餘核對：標記解析、`--no-overflow` 名額判斷、main 紅時維持 CAP+1、已歸檔／修正分支已合入不再派、同一單只記一次 log，都與 commit 目的相符；reference 檔與 TRIAGE-procedure.md 已同步；未見無關改動、繞過防護或憑證外洩。現有 8 項新測試都只放一張單，沒有涵蓋上述情境。

附註（不列為退回理由）：偶發單修正期間若 main 因別的原因變紅，`fix_dispatch` 會在該單返回，不會執行 `red_triage`，新的失敗不會由此寫 triage 單。這符合「有未修的 verify-fail 單就不另開」的現行規則，但偶發單不再因 main 綠過而結案，發生機會變高；修正時可一併考慮。
