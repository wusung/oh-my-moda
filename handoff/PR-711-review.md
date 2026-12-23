**Task ID:** PR-711-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #711（分支 `pr/tmp-gc`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 1ca6ed10176977b005e6b87a302d7ef2233caa1d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/PR.diff | 607／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1ca6ed10176977b005e6b87a302d7ef2233caa1d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-711-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1ca6ed10176977b005e6b87a302d7ef2233caa1d
**Review：** FAIL
- scripts/py/tmp_gc.py｜實作缺陷｜`SHARED` 漏了產品執行中會重讀的 `/tmp/ommd-settings-override.json`，會被當成測試殘留刪除。`ommd --settings '<JSON>'` 把設定寫到這個固定路徑（crates/oh-my-moda-cli/src/args/apply.rs:33），並以 `OMMD_SETTINGS_FILE` 指向它。該檔只在啟動時寫入，之後不保持開啟，所以 6 小時後 mtime 閒置與 /proc 檢查都擋不住，`judge` 回 DEL。後果：(1) 仍在執行的互動 session 每次顯示提示框都重讀設定（statusline.rs:93-104），`sessionRecap` 也是每次讀檔（session_recap.rs:27），刪檔後 `--settings` 的這些值失效；(2) `blockReads／blockWritesOutsideWorkingDirectories` 在第一次用到時才載入（block.rs:94-132，不存在的檔直接略過），session 啟動後閒置超過 6 小時才首次呼叫工具時，由 `--settings` 開啟的讀寫限制不生效，也沒有警告。修法：把此檔名列入一律 KEEP，補一個閒置超過門檻仍保留的測試，並同步 tmp_gc.py 檔頭與 automation.md、scripts.md、roles.md 的保留清單。

範圍與依據：以上由讀碼得出，沒有執行測試或重現。scripts/ 內沒有以 `--settings` 啟動 ommd 的呼叫，影響對象是手動以 JSON 字串啟動且執行超過 6 小時的 session。

其餘核對沒有發現問題：共用根目錄 `ommd-<uid>`／`ommd-<uuid>` 保留、中途重掃失敗即停並重判當前項、含大檔的項目不刪，三項修正都已在程式與測試中；符號連結不跟隨；mem_gate 的警告只走 stderr，swe-fix-start.sh 與 pump.sh 的呼叫不受影響；TSV 格式與 pump.sh `push` 相符；test_pr_gc 以 `TMP_GC_ROOT` 隔離真的 /tmp；reference 檔已同步。
