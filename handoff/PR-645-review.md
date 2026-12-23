**Task ID:** PR-645-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #645（分支 `pr/release-empty-rc`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 7ecbd43a6c2d2b02f86590663de651eb94f16edf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/PR.diff | 767／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7ecbd43a6c2d2b02f86590663de651eb94f16edf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-645-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7ecbd43a6c2d2b02f86590663de651eb94f16edf
**Review：** FAIL
- scripts/release.sh｜實作缺陷｜承載為 `same-tree:<基底>` 的項目需要 revert 時，正式版檢查會漏擋。line_state 尾端的 REVS 排序只保留 `git rev-list "$BASE"` 裡有的 commit（`($1 in o)`），`same-tree:…` 不是 commit，整列被濾掉；本 PR 只在濾掉前以 norevert 寫進 BPERR。promote_check 判斷「最新 rc 含計畫排除的任務／main 已 revert 的合併」只看 `${#REVS[@]}`，不看 BPERR，因此 REVS 為空時不再回 WAIT。情境：sha 鍵無差異 backport 記入 rc.3（承載 same-tree）→ PM 計畫排除該任務或 main revert 該合併 → 出版 FAIL、沒有新 rc，但 rc.3 若已部署、回歸沒有新失敗、任務皆已判定，推進器規則 1b 的 `release.sh --promote` 仍會把 rc.3 打成正式版，內含應拿掉的內容。出版 FAIL 與 triage 單都不擋 --promote。改動前的承載一律是真 commit，同情境會 WAIT，屬本 PR 新增的退步。修正方向：promote_check 對承載不明而需 revert 的項目同樣回 WAIT（例如 line_state 另記這些項目供 promote_check 判斷；不要直接以整個 BPERR 判斷，以免無關的 backport 不合規也擋正式版）。請在 ER「承載不明」段補 `--promote-check` 斷言（計畫排除、main revert 各一）；現有 ER 段只驗 --plan-picks 與出版 FAIL。
- scripts/py/rc_same_tree.py｜需求待釐清｜norevert 指示執行 `backport-register.sh <main 合併 sha12> <版號>`，但承載不明的主要來源正是同一個 sha 鍵的無差異 backport，分支 `<sha12>-backport-v<版號>` 若還在，backport-register.sh 會以「分支已存在（要重做請先由 lead 刪除該分支與 worktree）」拒絕。請確認是否在訊息與 release.md 補上「先由 lead 刪除舊分支與 worktree」，並以 e2e 走完「承載不明 → backport 取代 → 恢復出版」；目前測試停在 FAIL，沒有驗證復原路徑。

審查方式：讀完 PR.diff 全部內容，對照 main 上的 scripts/release.sh、lib-release.sh、pump.sh、backport-register.sh、py/promote_gate.py、py/promote_carry.py、py/backport_cover.py 靜態推演；沒有執行測試，上述情境未實跑。

上一輪兩項的處理：承載改以 patch-id 在基底第一父鏈找唯一且未被 revert 的 commit，找不到就標記，不再拿基底 rc commit 去 revert，原缺陷的 revert 路徑已修正；任務補進基底 rc 報告「- 任務：」並 commit，promote_gate 的 --ids 會涵蓋。第一項的標記做法帶出上面的 promote_check 漏擋。

其餘核對沒有發現問題：tree 不同或 absorb 出錯時照常出 rc；凍結線 rc.1 重試不適用；release_hot.py 的結案標記、歸線與時間判斷和文件一致；每條線開跑前重讀計畫，dry-check 不受影響；reference 兩檔已同步更新；未見憑證外洩、備份暫存檔或改動 hooks／權限設定。
