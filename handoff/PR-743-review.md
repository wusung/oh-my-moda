**Task ID:** PR-743-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #743（分支 `pr/pump-close-busy-swe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 3988df785064d0c203be19df783a588c23ccca1d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/PR.diff | 523／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-743/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3988df785064d0c203be19df783a588c23ccca1d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-743-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3988df785064d0c203be19df783a588c23ccca1d
**Review：** FAIL
- scripts/py/swe_close.py｜實作缺陷｜BUSY_RE（檔案第 45 行）的「shells?」「bash(?:es)?」後面只要求字界，「still running」是選填，因此 CC 合併工具呼叫的摘要列「Ran 2 shell commands」會以「2 shell」命中（同理「3 bash commands」、「1 bash scripts/…」）。REQ-315 第 88 行已記錄 CC 會顯示「Ran 2 shell commands」。已完工、沒有背景工作的 swe，只要最後 40 行有這種列就被判為背景工作中，延後到 BUSY_MAX（3600 秒）才關 tab，期間佔住 swe 名額，違反驗收「PR 已合入且沒有背景工作 → 照常關閉」。修正：排除後接 command／script 等字的情況，或只認「N shells still running」與底部狀態列的「· N shells」；test_screen_busy_patterns 補「Ran 2 shell commands」「Ran 3 bash commands」「1 bash scripts/x.sh」為不命中，並補一則畫面含此列 → 關 tab 的測試。

判定依據為讀碼與正規式比對，本 tab 不能執行測試。其餘核對結果：改派判定、延後計時與上限、關閉失敗回 1、pump.sh 結束碼接線、reference 同步皆與 commit 宣稱相符；未見繞過防護、憑證外洩或無關改動。

修正時一併考慮（不列為退回理由）：screen_busy 掃最後 40 行的捲動紀錄，背景工作結束後舊的「2 shells still running」列若還在範圍內，也會繼續延後到上限；只看底部狀態列或最後一則完成列可避免。
