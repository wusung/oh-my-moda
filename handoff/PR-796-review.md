**Task ID:** PR-796-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #796（分支 `pr/proc-hidden`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 9bd2e607b01e992f85364bb16cb9e90f251232b4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/PR.diff | 539／47 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9bd2e607b01e992f85364bb16cb9e90f251232b4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-796-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9bd2e607b01e992f85364bb16cb9e90f251232b4
**Review：** FAIL
- scripts/py/sandbox_gc.py｜實作缺陷｜apply() 刪除前重查改為 `S.unknown_procs()`，未傳 `pane_cwds`；規劃時 gather() 經 collect_facts 以 herdr pane cwd 作為證據。重查的證據少於規劃時，若某讀不到 cwd／exe 的行程只靠 pane cwd 涵蓋該沙盒，且 pane 在規劃後才改進入該沙盒，重查不會 SKIP，仍會 rmtree。修正：重查時同樣傳入 pane_cwds（或沿用規劃時的 facts），使重查不弱於規劃。
- scripts/py/wt_target_gc.py｜需求待釐清｜covers 判定先於孤兒 ommd 例外執行。孤兒 ommd 的 exe 恆讀不到，只要其 PWD／argv／TMPDIR 落在某 worktree 內即 KEEP，須人工清除；無任何證據的 ommd 則涵蓋全部 worktree（wt-cleanup 全部 ACTIVE、各 GC 全部 KEEP）。磁碟 95% 壓力下，這與 2026-12-23 GC-backport-target 修正（孤兒 ommd 不得永久擋住 target 回收）衝突。請 coordinator 確認此裁決仍成立，或改為孤兒 ommd（ppid=1、無 pane）另行判定。

驗證範圍：PR.diff 1111 行全部讀完；以讀碼核對 proc_guard 的 covers 語義與 test_proc_guard、test_tmp_gc、test_park_wait、test_wt_sweommd、wt-cleanup-test 的斷言一致。未執行測試（唯讀環境）。checks.md 的 scripts/tests/hooks-test.sh:789–790（moda-master-key）不在本 PR diff 內（diff 僅改第 39 行），非本 PR 引入。依 reference 檔同步性：lifecycle §7、scripts.md、automation.md 規則 2 已同步 D-187 行為。
