**Task ID:** PR-820-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #820（分支 `pr/watch-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 0df90c12b0d39362b09ef3992730be742bca8f55
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/PR.diff | 303／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0df90c12b0d39362b09ef3992730be742bca8f55`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-820-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0df90c12b0d39362b09ef3992730be742bca8f55
**Review：** FAIL

本 PR 宣稱以 cron 每 5 分鐘監看 coordinator-watch，停住時停舊行程、確認全數結束後重啟。以下三項使該目的無法達成（依靜態閱讀推得，未執行程式）。

- scripts/py/watch_guard.py｜實作缺陷｜cron 預設環境找不到 herdr。輸入：依 scripts.md 新增列以 cron 執行（預設 PATH=/usr/bin:/bin），patrol.log 停住逾 900 秒且 pump 未執行。herdr 位於 /home/ubuntu/.local/bin（/usr/bin、/usr/local/bin 皆無），watch_guard.py:117 經 :154 的 subprocess.run 拋出未捕捉的 FileNotFoundError。結果：行程以 traceback 結束，不重啟，patrol.log 無任何紀錄。修正：腳本內補 PATH 或用 herdr 絕對路徑，並加對應測試。
- scripts/py/watch_guard.py｜實作缺陷｜停舊行程後留下孤兒監聽程序，重啟後重複執行。輸入：coordinator-watch.sh 主程序停在前景 sleep 600（coordinator-watch.sh:62）。Bash 等前景指令結束才執行 trap，watch_guard.py:100-112 送 TERM 後 30 秒多半仍存活而被 KILL，coordinator-watch.sh:36 的 kill 0 不會執行。pgrep（watch_guard.py:85）只比對 scripts/coordinator-watch.sh，keep 子殼被 TERM 結束，其子程序 watch-files.sh、event-watch.sh、quota-watch.sh、ommd-agent-report.sh 仍存活。主程序先前已被 SIGKILL 時同樣如此。結果：:186 再啟一組，watch-files 等沒有單一執行鎖，同一事件重複推送給 agent；log 卻記「舊 coordinator-watch 已停」。修正：以整個行程群組停止，或把子程序一併列入停止與確認。
- scripts/py/watch_guard.py｜實作缺陷｜herdr 失敗被吞掉並記成成功。輸入：`herdr pane run` 回非 0（例：pane 剛關閉、herdr server 異常）。watch_guard.py:155 對 rc 非 0、1 回空字串，對 rc 1 視同成功，:186 不檢查結果。結果：:187 寫「已在 pane … 啟動 coordinator-watch」並 exit 0，實際未啟動。同一原因使 `herdr tab list` 失敗時被記成「找不到 watchdog 分頁」（:177）。修正：pane run 檢查 returncode，失敗寫 log 並回非 0。

**備註：**
- 已安裝的 crontab 內容不在本 PR，且未能查核；若該行自行設定 PATH，第一項僅在該行環境下不發生，腳本與文件仍未寫明此前提。
- scripts.md 新增列只有 3 欄，缺「輸出／exit code」欄。
- test_watch_guard.py 未涵蓋實際重啟路徑（非 dry-run 的停舊與 pane run）。
- 存活判定只看 patrol.log 末筆時間；watchdog 已死但其他腳本持續寫 patrol.log 時不會判定停住。
- PROC-review-stall 交接單記「待使用者確認 cron 方案」；本腳本檔頭記 2026-12-25 已同意，該單尚未補記。
