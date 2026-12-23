**Task ID:** PR-645-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #645（分支 `pr/release-empty-rc`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 62cca8f2a4cc70965ce5555c712acce981b2690d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/PR.diff | 840／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `62cca8f2a4cc70965ce5555c712acce981b2690d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-645-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 62cca8f2a4cc70965ce5555c712acce981b2690d
**Review：** PASS

審查方式：讀完 PR.diff 全部內容，對照主工作樹上的 scripts/release.sh、lib-release.sh、backport-register.sh、py/backport_cover.py、py/close_marker.py 與前兩輪退回單靜態推演；沒有執行任何測試，測試結果以 CI 為準（coordinator 回報 release-e2e 全套未在本機跑）。

前兩輪意見的處理：承載不再記基底 rc commit，改以 patch-id 在「切點..基底」第一父鏈找唯一且未被 revert 的 commit，找不到記 same-tree 標記。line_state 在 REVS 排序濾掉標記之前先取出 NOREVS，且在 backport 取代之後才取，promote_check 對它回 WAIT，正式版漏擋已修正；判斷不看整個 BPERR，無關的 backport 不合規不會誤擋正式版。本線任務補進基底 rc 報告「- 任務：」並 commit。復原路徑（刪除舊分支、重新登記、封存、取代）與 backport-register.sh、backport_cover.py 的行為相符，ER 段已有對應斷言，含計畫排除與 main revert 各一的 --promote-check。

其餘核對沒有發現需退回的問題：tree 不同或 absorb 出錯時照常出 rc；凍結線 rc.1 重試不適用；已登記的無差異 backport 只在 head 相同且登記基底為目前基底或其祖先時略過，重新登記的新 head 不受影響；release_hot.py 的歸線、時間與結案判斷和文件一致；每條線開跑前重讀計畫，dry-check 不受影響；reference 兩檔已同步；未見繞過防護、憑證外洩或備份暫存檔。

觀察（不擋合併）：promote_check 的 WAIT 判斷由純 bash 改為依賴 `rc_same_tree.py revs-wait` 的輸出，沒有檢查 exit code；該腳本若執行失敗，輸出為空，會被當成沒有要拿掉的內容而繼續往下檢查。同函式的 backport_ids.py gate 已採「失敗不可當空清單」的寫法，建議後續比照，失敗時回 WAIT；line_state 取 NOREVS 的 `unknown` 呼叫同理。
