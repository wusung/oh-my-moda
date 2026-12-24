**Task ID:** PR-778-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #778（分支 `pr/park-scan-fix`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** a4d1eb9e06d46fc8f96ea31c211cd80fe2f69c5f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/PR.diff | 99／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a4d1eb9e06d46fc8f96ea31c211cd80fe2f69c5f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-778-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a4d1eb9e06d46fc8f96ea31c211cd80fe2f69c5f
**Review：** PASS

改動符合 commit 宣稱的目的（handoff/PROC-tla-swe-lifecycle-coordinator.md 缺陷 2、3）。缺陷 2：`pr_opened` 除了指向本任務，還要求紀錄的 Head 含分支目前 commit；歸檔紀錄須有「已合入」行；worktree 與分支都不在時只看「已合入」行。Head 與「已合入」行的格式與 task_pr.py、pr_merge.py 寫出的一致，祖先方向正確，git 失敗時傾向通知而非漏通知。PR #757 要求的「開 PR 後再寫 Reply 不重新通知」仍成立。缺陷 3：CLOSED 比照 MERGED 檢查原 tab，tab list 無法解析時不發；快照更新順序未變。新增 4 項測試涵蓋上述情況；automation.md、roles.md、scripts.md 已同步。未見繞過防護、憑證外洩、無關改動或備份檔。以上為讀碼結論，本角色沒有 Bash，未執行測試。

不影響判定的提醒：（1）前置 PR 已 CLOSED 而原 tab 仍開著時，`evaluate` 回 NO，規則 2 會照常催原 swe 開 task PR，本 PR 後 2b 也不再通知 lead；swe 若照做開出 PR，`pr_opened` 成立，lead 就不會收到裁決通知，與 PROC-park-waiting-swe 建議 4「通知 lead 裁決，不自動開工」有落差。tab 不發通知是缺陷 3 明文要求，故不列退回；建議與「前置 PR CLOSED 時規則 10 自動重派」一併定案，例如 CLOSED 時規則 2 也不催開 PR。（2）task PR 在 GitHub 關閉但紀錄仍留在 handoff/（未歸檔）且分支沒有新 commit 時，仍視為已開 PR、不通知；作廢時須把紀錄移到 archive/。
