**Task ID:** PR-757-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #757（分支 `pr/park-waiting-swe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 00848b5068bce65d92e502144f03dbea3a5bd755
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/PR.diff | 783／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `00848b5068bce65d92e502144f03dbea3a5bd755`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-757-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 00848b5068bce65d92e502144f03dbea3a5bd755
**Review：** PASS

已讀完整份 diff（11 檔），並對照 repo 內的 pump.sh、swe_facts.py、swe_close.py、backlog.py、close_marker.py、herdr-prompt-guard.sh、work_audit.py（相關段落）與前四次退回意見。本角色沒有 Bash，以上為讀碼結論，未執行測試；coordinator 的 Done 寫明 hooks-test 當時仍在背景執行，結果須以 CI 或該次輸出為準。

第 4 輪退回的一項已修正：`scan` 改以 `STOP_STATES`（Pending／Pending-Impact／Deployed／Done）判斷停止，In Progress 與 Redo 照常通知；兩則通知文字與 automation.md、roles.md、scripts.md 已同步，測試涵蓋六種狀態，以及 Redo 在 MERGED、CLOSED 時仍通知。前幾輪的修正仍在：已開 PR 以紀錄內容判斷、關 tab 前套用 `swe_close.py` 的 `reassigned`／`busy`、原 tab 仍開著時不發 MERGED 通知、裁決行以快照排除停放時已有的內容。

防護核對：hook 只在 handoff 階段且 park_wait.py 回 exit 0 時多放行一種情況，查詢失敗、標記在圍欄區塊或引用內、有未提交改動、前置 PR 非 OPEN 都照擋。checks.md 列的疑似憑證是受保護路徑說明與既有測試行，本 PR 沒有新增憑證內容。

不擋合併的邊界情況（前次已提，coordinator 註明本輪未處理）。其一：前置 PR 狀態有 300 秒快取，lead 若在 PR 關閉前或剛關閉時就寫下裁決行，該行會進快照，之後仍會收到裁決通知，須再寫一行新的才停。其二：worktree 只有未追蹤檔時判 HOLD，推進器不催也不關 tab，名額會佔到前置 PR 有結果為止。
