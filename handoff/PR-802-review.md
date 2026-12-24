**Task ID:** PR-802-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #802（分支 `pr/rc-consent-gate`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 977814acce08e493a8825873185963d2490ae1ba
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/PR.diff | 290／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `977814acce08e493a8825873185963d2490ae1ba`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-802-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 977814acce08e493a8825873185963d2490ae1ba
**Review：** PASS

### 審查摘要

審查範圍為 PR.diff 全部 8 檔（290 新增／9 刪除）與 commit 977814acc、489912a40、f92b710c6 宣稱的目的（rc 啟動書面同意閘門，覆蓋 pump 規則 1、batch-done.sh、pr_merge.py 收尾三個啟動點）。實作缺陷：未發現。rc_consent.py 的首行逐字比對對行首空白、BOM、大小寫、版號不符、不可讀（目錄、非 UTF-8）皆判為沒有同意；三個啟動點都在 release.sh 啟動之前經閘門，無同意分支只留 --dry-check 並記「待同意」；diff 內未見 kill、pkill、SIGTERM 或對 .release.lock 的操作，已啟動的 rc.2 不受影響；未見憑證、衝突標記、備份檔、繞過防護的改動。reference/release.md 第 79～81 行的同意規則已在 main，與本 PR 一致。

### 需求待釐清（不阻擋 PASS，請 coordinator 裁決）

release.md 第 80 行寫「batch-done.sh 只可執行 --dry-check 並回報結果，不啟動；是否出版由同意檔決定」。本 PR 的 batch-done.sh 在同意檔齊備時會啟動 release.sh。依「由同意檔決定」解讀為一致，但「不啟動」字樣與實作並存，請確認是否需要把 release.md 第 80 行改為明示「有同意時啟動」。

同意檔 RC-consent-*.md 不受 git-guard 限制，任一 agent 可寫入即可通過閘門。rc_consent.py 檔頭已將寫入者限制列為待使用者裁決項；本判定不將其列為實作缺陷。

### 未執行項

本次審查權限僅 Read、Grep、Glob 與本單 Edit，未執行 scripts/tests/test_rc_consent.py 與 scripts/tests/pump-blocker-test.sh（L1c、L1d）。結論依靜態閱讀與交叉比對 pump.sh、batch-done.sh、pr_merge.py、reference/release.md 得出，測試結果需由有執行權限的一方補跑確認。
