**Task ID:** PR-526-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #526（分支 `pr/sandbox-gc`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 0ee95d72ad6367579b0e961ac6b228c75e66325c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-526/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-526/PR.diff | 411／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-526/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-526/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-526/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0ee95d72ad6367579b0e961ac6b228c75e66325c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-526-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0ee95d72ad6367579b0e961ac6b228c75e66325c
**Review：** PASS

本 PR 依規則 16 (c) 新增 scripts/py/sandbox_gc.py，並把它串進 disk_gc.py 的每小時區塊（wt_target_gc.py → sandbox_gc.py → wt-cleanup.sh），同時同步更新 automation.md、scripts.md 與兩支測試。逐項核對如下：
- 與規則正本一致：sandbox_gc.py 只處理 ommd-sandbox/ 直接子目錄；符號連結、realpath 逃逸、SANDBOX_GC_KEEP_RE（預設 ^qa-brief$）、有 herdr pane／行程 cwd、閒置未達保留時數（normal 24 小時／pressure 6 小時）一律 KEEP；其餘 DEL，--apply 前重掃行程 cwd 並重判，herdr／行程掃描失敗拒絕 --apply；輸出與結案碼（DRY／DONE／PARTIAL／SKIP／FAIL）符合 scripts.md 規定。
- disk_gc.py execute() 在 target-gc 與 wt-cleanup 之間呼叫 sandbox_gc.py，並以 mid2 盤點分離 wt-cleanup 的釋出量；[gc] 日誌每次評估都寫，plan 乾跑的 DISK 行不變。
- 測試與實作自洽：test_sandbox_gc.py 覆蓋分類、應用、mtime 向下一層、壓縮保留、環境變更、herdr 拒絕、不存在的 base；test_disk_gc.py 的 fake_run 與 pump 順序（wt_target_gc → sandbox_gc → bash）與磁碟用量序列 [95,85,85,84]，以及 run_sandbox_gc 的正規解析（DONE／PARTIAL／FAIL／逾時）相符。
- 無憑證外洩、無備份／暫存檔、無衝突標記、無對 git-guard／merge-guard／hooks／權限設定的繞過；pr_policy.py 未動，非資源／策略面，PASS 後由 platform 以 merge commit 合入 main。
