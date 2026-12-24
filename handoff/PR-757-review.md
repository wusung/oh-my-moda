**Task ID:** PR-757-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #757（分支 `pr/park-waiting-swe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f63dbe356a2a63fc3d04dcc22b16a1591103366c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/PR.diff | 771／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f63dbe356a2a63fc3d04dcc22b16a1591103366c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-757-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f63dbe356a2a63fc3d04dcc22b16a1591103366c
**Review：** PASS

已讀完整份 diff（11 檔），並對照 repo 內的 pump.sh、swe_facts.py、swe_close.py、work_audit.py、pr_lib.py、backlog.py、close_marker.py、swe-fix-start.sh 與前三次退回意見。本角色沒有 Bash，以上為讀碼結論，未執行測試；測試結果只見於 coordinator 的 Done 段。

第 3 輪退回的三項都已修正：（1）`park_wait.py pump` 關 tab 前經 `close_guard` 套用 `swe_close.py` 的 `reassigned`／`busy`，任一成立即 HOLD；程序豁免只剩本 tab pane 的 agent 與根殼層，node 與 agent 開的背景 shell 會擋。（2）`scan` 收到本輪 tab list，原 label 的 tab 仍開著或清單無法解析時不發 MERGED 接續通知。（3）CLOSED 的裁決只認結案行或實際存在的 swe 派工單路徑，並以前置 PR OPEN 時的快照排除既有內容。三項都有對應測試；舊單再編輯造成重複通知的問題也改以 swe 編號判斷。

hook 維持 fail-closed：只在 handoff 階段且 `park_wait.py check` 回 exit 0 時放行，查詢失敗照擋；hook 設定為逾時 10 秒、onFailure block。reference 四檔已同步。checks.md 列的疑似憑證是受保護路徑說明與測試行，本 PR 沒有新增憑證內容。

不擋合併的邊界情況一：`scan` 找較新派工單時用檔名 `<TaskID>-*.md` 比對，沒有核對該單的 Task ID；同前綴的子單或 backport 單（例：`D-194-backport-v0.10.0-rel-swe-<較大編號>.md`）會被當成已派接續而停發通知。work_audit 以 Task ID 完全相符判斷，仍會把停放單歸給 lead。建議後續改用 `ticket_tid` 比對。

不擋合併的邊界情況二：停放判斷用的是本輪開頭取得的 pane 清單，不像 wait／done 路徑先即時查 `is_idle`；lead 剛好在同一輪內 prompt 該 swe 時，仍可能被關 tab。此時 worktree 已確認乾淨，已提交的內容不會遺失。建議後續在關 tab 前即時再查一次 agent 狀態。
