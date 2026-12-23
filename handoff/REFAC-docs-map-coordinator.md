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
