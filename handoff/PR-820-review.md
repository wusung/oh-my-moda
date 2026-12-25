**Task ID:** PR-820-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #820（分支 `pr/watch-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d20096f3ca5783e737eff0ae6606824291742c7d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/PR.diff | 435／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-820/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d20096f3ca5783e737eff0ae6606824291742c7d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-820-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d20096f3ca5783e737eff0ae6606824291742c7d
**Review：** PASS

PR.diff 共 3 檔、只有新增，內容與 4 個 commit 宣稱的目的一致。已靜態核對：patrol.log 時間格式（`lib-roles.sh` 的 `ts` 為 `%F %T`）、pump 鎖路徑（`coordinator-watch.sh:24` 的 `$COORD/.pump.lock`）、停止流程（TERM→KILL→確認殘留）、`herdr pane run` 失敗回傳非 0。未發現憑證外洩、繞過防護或刪除既有行為。本 tab 只讀，未執行單元測試，也未實機驗證 cron 與 herdr。

**備註：**
- 停住判定看 patrol.log 全檔末筆，其他腳本與 hooks 也寫同一檔；watchdog 已死但他者持續寫入時會漏判（推測性風險，可改看 coordinator-watch 專屬的心跳檔）。
- `watch_pids` 在 pgrep 回傳 0／1 以外（含逾時、找不到執行檔的 127）時回空清單，之後仍會啟動新的 coordinator-watch；此時舊行程若還在會重複執行。建議查詢失敗即中止、不重啟。
- `WATCH_CMD_MARK` 不限定 `--root`，其他 checkout／沙盒中以 bash 執行的 `scripts/coordinator-watch.sh` 在重啟時會連同其行程群組一起被停。
- `coordinator-watch.sh:36` 的 `trap 'kill 0' EXIT INT TERM` 處理後不 exit，收到 TERM 未必結束，可能要等 30 秒後的 KILL；本 PR 有 KILL 備援。
- cron 環境下 herdr CLI 能否連到 server 未在 diff 內驗證；上線前建議用 `env -i` 加 `--dry-run` 實測一次，確認 pane 不是 None。crontab 安裝不在本 PR 內。
- `reference/automation.md` 的 watchdog 段（第 23 行「coordinator 負責」重啟）未提及 watch_guard 自動重啟；`scripts.md` 新增列只有 3 欄，缺「輸出」欄。
