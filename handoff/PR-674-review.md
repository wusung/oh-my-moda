**Task ID:** PR-674-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #674（分支 `pr/release-include-line`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 95a6aae069cf079df43447de8cc7c12769816961
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/PR.diff | 159／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `95a6aae069cf079df43447de8cc7c12769816961`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-674-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 95a6aae069cf079df43447de8cc7c12769816961
**Review：** PASS

審查方式：唯讀核對 PR.diff 全文，並對照主 tree 的 release.sh、lib-release.sh、bash_lint.py 與 lib-e2e.sh；沒有執行單元測試或 e2e。

核對結果：include_line.py 的改歸條件與 commit 訊息、release.md 一致（合併全部納入較新版號、原線最新 rc 不含、取最舊版號、非待正式線則取消歸屬）。release.sh 的呼叫位置在 INCLM、TASKMERGES、OWNER 算完之後、UNASSIGNED 之前，順序正確；INCLM、TASKMERGES、合併清單的鍵都是 40 位 hash，可直接比對。原線沒有 rc 時視為不含，與 line_state 的「不屬本線」revert 相符。程式失敗或無輸出時歸屬不變。開放線切分支後，切點紀錄雖不列該任務，load_lines 重新推導仍會改歸新線並列入 rc 報告，IL 段 e2e 有涵蓋。新增的 bash 依 bash_lint 規則判讀不違規；reference 已同步更新；沒有無關改動、繞過防護或憑證。

觀察一（不擋合併，本 PR 前行為相同）：改歸後同一任務若再有修正合入 main、而該合併未另外以 sha 納入，「全部納入」不再成立，任務會歸回原凍結線，且原線會單獨挑這個修正（基礎合併不在該線，可能衝突）。操作上每個後續合併都要一併 `--include`；建議在 release.md 補這一句。

觀察二（不擋合併，本 PR 前行為相同）：新線已凍結但 rc.1 尚未成功時，若原線先出正式版，新線切點紀錄不含該任務，任務可能不列入新線的「- 任務：」；合併內容仍以 sha 納入保留在新線。
