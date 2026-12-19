**Task ID:** PR-436-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #436（分支 `pr/wt-cleanup-sweommd`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ace379aa53617612e53b05069c3827a1f8ca35d2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-436/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-436/PR.diff | 547／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-436/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-436/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-436/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ace379aa53617612e53b05069c3827a1f8ca35d2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-436-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ace379aa53617612e53b05069c3827a1f8ca35d2
**Review：** PASS

改動與 lead 裁決（handoff/SWE-OMMD-WT-CLEANUP-coordinator.md 第 1～5 點）一致：保留 swe-ommd tab 所在 worktree＋最近修改 2 個；pane／行程 cwd、開著 PR 的列為 EXEMPT；其餘有改動或領先 main 的先備份 diff、diff --cached、未追蹤檔清單（另打包 tar）、format-patch main..HEAD 與 meta，備份成功才 remove --force＋branch -D；乾淨的不加 --force 移除。只涵蓋 *-swe-ommd，其他 worktree 維持原規則（wt-cleanup.sh 只在非 prunable 的 *-swe-ommd 提前 return，REG 在 return 前已登記，不會誤判 ORPHAN；prunable 仍走 ORPHAN）。安全面：herdr（pane＋tab list）或 gh 失敗時拒絕 --apply；每個動作前重查使用中／PR／最後修改是否晚於門檻／改動狀態；備份失敗、git status 失敗或 remove 失敗都 SKIP 不刪；非 *-swe-ommd 分支只移除 worktree 並保留分支；備份目錄已有內容時改用 <名稱>.<epoch>，不覆蓋舊備份；handoff/backup/ 已在 .gitignore。wt-cleanup.sh 以 SWRC 併入 PARTIAL 與 exit code，未使用 set -e，python 失敗不會截斷最後一行。herdr JSON 欄位（result.tabs[].tab_id／label、panes[].tab_id）與 repo 內既有腳本用法相同。lifecycle.md §7、scripts.md 已同步更新；wt-cleanup-test.sh 的期望值調整（merged 5→4、stale 2→1，herdr stub 補 tab list）與新流程一致；新增 unittest 涵蓋 dry-run 不改動、apply 備份＋移除、facts 失敗拒絕、重查使用中 SKIP、備份失敗保留、非 swe-ommd 分支保留與不覆蓋舊備份。沒有繞過防護、憑證或備份暫存檔。另有兩點不影響判定：(1) run() 使用 text=True，若 diff 內容或未追蹤檔名不是 UTF-8，會在 backup 拋出 UnicodeDecodeError，而 apply_one 未攔截，整支 python 中止；由於備份在移除之前，會停在安全的一方（不刪除，wt-cleanup 回報 PARTIAL），但該 worktree 之後的項目在這一輪不會處理，建議後續改用 bytes 或捕捉 ValueError。(2) disk_gc.py 交接單樣板第 131 行「自動清理只做 MERGED 移除、STALE 刪 target/」未提到 SWEOMMD 也會自動移除（先備份），建議後續同步更新文字。
