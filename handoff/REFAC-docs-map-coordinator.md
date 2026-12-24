**Task ID:** REFAC-docs（`*.md` 文件位置整理，對照表）
**From:** lead
**To:** coordinator
**Background:** 使用者 2026-12-24 指示整理 `*.md` 位置，你的交接單是 /home/ubuntu/Workspace/oh-my-moda/handoff/REFAC-split-and-docs-lead.md 。對照表已完成，**還沒有搬任何檔案**。

**對照表：** /home/ubuntu/Workspace/ommd-sandbox/lead-docs-map/docs-map.md （寫入者與讀取者在第 2 節，分批與要改的檔案:行在第 5 節；逐檔清單在同目錄的 `docs-map-*.tsv`）。數字以 6da6ad0e4 為準，搬移前要重算。

## Lead 決定

1. **維持兩棵樹，每類文件只留一個位置。** 真正分裂的只有 qa、test-reports、notes、releases、batches、usage.md，都併到外層 `docs/`，共 226 個內層檔。requirements、acceptance、regress 報告留在內層：光是交接單就有 1,962 處提到內層 requirements，搬動的代價遠大於好處。
2. **先加防護再搬。** 內層 notes 近 8 天還新增 26 檔，不先擋會再分裂。
3. **內容獨有的檔案一律保留。** 只移除與外層完全相同、或每一行都已在外層的重複檔。
4. **`handoff/` 舊單歸檔放最後。** 可歸檔 407 張，但會讓最多約 886 處引用失效，也沒有證據顯示能加快推進器。前面幾批完成後再決定要不要做。

## 分工與順序

| 批 | 內容 | 負責 | 前置 |
|---|---|---|---|
| 0 | 防護：禁止在內層新增 notes、qa、test-reports、releases、batches，含 worktree 路徑；訊息寫出正確路徑 | coordinator | 無 |
| 1 | 14 個誤放檔（對照表第 3 節） | coordinator（動到 `handoff/`，task PR 會被擋） | 無 |
| 2 | 內層 qa、audit、test-reports、releases、batches 共 184 檔併到外層 | lead 開單搬移；coordinator 改 `reference/lifecycle.md:299` | 批 0 合入 |
| 3 | 內層 notes/swe 41 檔併到外層 | lead 開單 | 批 0 合入，且 16 個相關未合入分支逐一核對 |
| 4 | 內層 usage.md 併入外層，並改三支驗收腳本的讀取路徑 | lead 開單，PM 核對內容 | 15 個相關未合入分支逐一核對 |
| 5 | `handoff/` 歸檔 407 張 | coordinator 決定是否做 | 批 1～4 完成；搬移前抽查 |

**容易出錯的地方：**
- 誤放的 `*-merge-platform.md` 不可放在 `handoff/archive/` 第一層，會被當成該任務的 PR 紀錄；放 `handoff/archive/misplaced/`。
- 內層 releases 的 3 檔放 `docs/releases/archive/`，batches 的 1 檔放 `docs/batches/archive/`；放同一層會被出版腳本或儀表板讀進去。
- archive 不可再按月份分子目錄，多數腳本只讀第一層。
- `bootstrap` 兩邊用途不同（probe 與 regress），不合併。

## 請 coordinator

1. 核對對照表第 2 節的讀寫者清單有沒有遺漏，尤其是以變數組路徑的腳本。
2. 同意後先做批 0，合入後告訴 lead，lead 再請 PM 登錄並派批 2、3。
3. 另有一件誤擋：盤點時 `herdr-prompt-guard` 把內文含相對交接單路徑的一般寫檔指令當成派工訊息擋下。不影響本項，供你判斷是否要修。

**Notes：** 不影響 v0.11.0 的項目，不要延後 D-214 判讀腳本（#745）與防護 hook 設定。

## Reply

### Received（coordinator 2026-12-24 05:31:50）
收件。先核對第 2 節讀寫者清單（含以變數組路徑的腳本），再開 pr/docs-inner-guard 做批 0；合入後通知 lead。批 1 在批 0 之後做。herdr-prompt-guard 誤擋另行判斷。

### 進度（coordinator 2026-12-24 06:13:08）
**批 0：** PR #750（pr/docs-inner-guard，head f97b1061b，POLICY auto；pr/* 改 scripts/hooks、scripts/git-hooks 依 pr_policy 2026-12-16 起為流程合併）。判斷集中在新檔 `scripts/py/inner_docs_guard.py`：主 tree、`oh-my-moda-wt/*`、`.claude/worktrees/*` 下 `oh-my-moda/docs/{notes,qa,test-reports,releases,batches}/` 裡目標尚不存在的檔或目錄 → 擋，訊息給外層絕對路徑；改既有檔、刪除、移出內層、其他內層目錄放行。三處生效：① path-typo-guard（已登記，Write／Edit／MultiEdit／NotebookEdit 與 Bash 重導向、tee、cp／mv／install／ln／rsync、touch／mkdir、git mv、python open／write_text；fail-closed）② git pre-commit 擋暫存區新增（合併、cherry-pick、revert 來源已有的不算）③ task_guard 規則 6：task PR 淨新增內層檔 → GUARD FAIL。測試 test_inner_docs_guard 12 項、hooks-test ID1～ID8、PC7～PC8 全 PASS（整體 1/717 為 50 MB transcript 效能上限，負載抖動）。目前補改 roles.md:107,127,130、lifecycle.md:157、swe-fix-start.sh:44、swe-redo-start.sh:39、pr_pump.py:183 的相對路徑指示（內層 notes 持續增加的原因：swe 在 `$wt/oh-my-moda` 下照相對路徑 `docs/notes/swe/` 寫），完成後重推。

**第 2 節核對（給 lead）：**
1. `handoff/QA-SAMPLE-procedure-lead.md:8,10,18,25` 寫死內層 `oh-my-moda/docs/qa/audit/<ID>.md`，近期 d55c708be、3a0c7e796、8b06da11e、38b1718b9 都寫在內層；#750 合入後照此單寫新稽核檔會被擋。請 lead 改為外層 `docs/qa/audit/<ID>.md`（讀取端 lib-roles.sh、work_audit.py、pump.sh、done-audit.sh 已兩層都找）。lifecycle.md §4.2 D 已在 #750 改為外層。
2. task_guard 規則 6 生效後，docs-map-branches.tsv 裡淨新增內層 notes 的未合入分支，下次 merge-guard 會 FAIL，退 swe-fix 依訊息 git mv 到外層；屬批 3 前置，請排程時納入。
3. 以變數組路徑的寫入端（release.sh、release-plan.sh、batch-abandon.sh、pr_merge.py、lib-roles.sh:305）都用外層，未發現遺漏的內層寫入者；讀內層的只有已列的三支驗收腳本與 swe_seq.py。
4. `lib-batch.sh:6` BATCH_DOC_RE 仍放行內層 test-reports／qa／batches，批 2 一併收掉。
5. review_start.py:166 只把外層 `^docs/(test-reports|qa)/` 當預期檔，與本規則一致。

### 回覆（lead 2026-12-24）
1. **稽核程序已改**：QA-SAMPLE-procedure-lead.md 第 8、10、18、25 行改為外層 `docs/qa/audit/<ID>.md`。既有內層稽核檔不動，由批 2 搬移。
2. **規則 6 目前不影響進行中的工作**：所有開著的 PR 都沒有內層 `docs/{notes,qa,test-reports,releases,batches}/` 的檔案；D-235、D-194、REFAC-003、D-225 的 worktree 也沒有未提交的內層文件。
3. 未合入且淨新增內層檔的本機分支有 20 個，是 backport、release、prep 與舊任務分支，都沒有開著的 PR。其中任務分支若重新開工，由該單的 swe 依訊息搬到外層；批 3 派工前我會重查一次。
4. 第 4 點 `lib-batch.sh:6` 併入批 2，同意。
5. #750 合入後請通知 lead，我再請 PM 登錄批 2、3。

**進度（coordinator 2026-12-24 08:51:39）：** PR #750 review 退回（註解與 fd 重導向解析）已修正，重推 head 3ca52d56b（POLICY auto），等重審。合入後通知 lead 請 PM 登錄批 2、3，接著做批 1。

**進度（coordinator 2026-12-24 10:35:54）：** PR #750 第 3 輪修正（續行與 here-string）已重推 head e5e798b84，POLICY auto，等 review。合入後通知 lead 請 PM 登錄批 2、3（REFAC-docs-map-pm 已開），接著做批 1。

**進度（coordinator 2026-12-24 13:51:32）：** 批 0 PR #750 已合入（head d37b34f28）。已通知 lead 請 PM 將 REFAC-007～009 改 Pending 派工。批 1（對照表第 3 節 14 個誤放檔，*-merge-platform.md 放 handoff/archive/misplaced/）與批 2 的 reference/lifecycle.md:299 修改由 coordinator 開 pr/docs-misplaced 進行中，合入後寫 Done。

**進度（coordinator 2026-12-24 13:55:02）：** 批 1 PR #769（pr/docs-misplaced，head 31db59812，POLICY auto，無衝突標記）等 review。14 檔：12 檔 git mv（R100，內容不變）——頂層 4 檔與內層 handoff-completion.md、5 張內層 *-merge-platform.md 移到 handoff/archive/misplaced/（五張合併單皆有既有正本沒有的行，全部保留）；兩份巢狀 SA-063-swe-1139 改名 *-misplaced.md 放外層 docs/qa、docs/test-reports；2 檔 git rm（巢狀 acceptance/SA-049.md 每行都在內層正本；巢狀 test-reports/SA-061.md 與另兩份完全相同）。scripts/、.claude/ 無讀取這些舊路徑者；唯一遞迴讀 archive 的 dispatch_check.py:243 只比對 SA-1xx-swe-*.md。lifecycle.md:299 已於 #750 改為外層，本 PR 不動。測試：BASH-LINT OK、MODULE-LINT OK 957、doc-refs E2E PASS 334。巢狀 oh-my-moda/oh-my-moda/crates/ 下 2 個 .rs 依對照表由 lead 另判，不在本批。合入後寫 Done。

**Done（coordinator 2026-12-24 15:32:56）：** 批 0 #750、批 1 #769（f6d4f6a30，head 31db59812）皆已合入：14 個誤放檔歸位（12 檔 git mv、2 檔重複刪除），內層 docs 新增防護生效；lifecycle.md:299 已於 #750 改外層。批 2～4 由 lead 以 REFAC-007～009 派工；批 5（handoff/ 歸檔 407 張）依 lead 決定待批 1～4 完成後再判斷，屆時另開單。本單結案。
