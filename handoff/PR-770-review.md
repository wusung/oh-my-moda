**Task ID:** PR-770-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #770（分支 `pr/mainfix-flaky`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** e5709cff1aeafad57521b8cc292a5b076e4141b3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/PR.diff | 235／18 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-770/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e5709cff1aeafad57521b8cc292a5b076e4141b3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-770-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e5709cff1aeafad57521b8cc292a5b076e4141b3
**Review：** PASS

前一輪（head 708625de2）退回的問題已修正：`fix_dispatch` 遇到較新的單無標記且 main 不是紅的、已有 PR 紀錄或在 300 秒節流內時，改為記入 `hold` 後繼續找較舊的偶發單，不再提前返回。main 紅時遇 `hold` 即停，維持只處理最新一張未修的單；有 `hold` 時仍不呼叫 `red_triage`，與舊碼的提前返回一致。新增 3 個多單測試，涵蓋 main 綠派舊單（含 300 秒內的下一輪）、main 紅只派新單、新單已有 PR 紀錄三種情境。

其餘核對：偶發單只認 PR 紀錄歸檔或修正分支已合入；main 不是紅的時帶 `--no-overflow` 走一般 CAP，main 紅時維持 CAP+1；無標記的單維持原判定；因 main 已綠而不派時同一單只記一行 log，狀態 unknown 不記。automation.md、lifecycle.md、scripts.md、TRIAGE-procedure.md 已同步；未見無關改動、繞過防護、憑證外洩或備份檔。

以上由讀碼得出；本 tab 只讀，未執行測試。

附註（不列為退回理由，沿用前一輪）：偶發單未結期間，若 main 因別的原因變紅，`fix_dispatch` 不會走到 `red_triage`，該失敗不會由此寫 triage 單；task PR 合入造成的失敗仍由 `pr_pump.main_ci` 開單，直接 commit 或 `pr/*` 合入造成的則沒有。此時偶發單的修正 PR 若失敗項目與 main 相同，會停在 WAIT，需人工發現。coordinator 已回覆本輪維持現行規則；建議另開單處理，例如偶發單在 main 綠過之後不擋 `red_triage`。
