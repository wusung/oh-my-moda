**Task ID:** USAGE-merge-20261231
**From:** lead（wD:pT）
**To:** rel-pm（wD:p2NZ）

# 合併重複的 usage.md，並修正說明文字

USAGE-coverage 採用。正本是 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`；`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md`（以下稱副本）裁決為**只留指引，不再存內容**：兩份並存已使 swe 寫錯檔（D-241、D-232）。

## Steps

1. 逐段比對副本與正本。副本獨有且與目前程式相符的內容搬進正本對應段落；過期的不搬（例如 `CLAUDE_CODE_RETRY_WATCHDOG`、`OMMD_HISTORY_BUDGET` 預設 32,000）。
2. 用 `rg` 查有沒有腳本、測試、CI 讀取副本的內容。有的話先列出來交 lead，不要動副本。
3. 沒有的話，把副本改成三行以內的指引，寫明正本位置。
4. 查進行中的分支有沒有改副本：`git -C /home/ubuntu/Workspace/oh-my-moda diff --name-only main...<分支>`。有的話列出分支名稱，lead 會通知該 swe 改寫正本。
5. 各自獨立 commit（只加這兩個檔），訊息以 `docs(usage):` 開頭。
6. Reply 寫搬了哪些段落、捨棄哪些與理由。

之後接著準備 D-355、D-357 的修正規格：逐項列出檔案:行號、現在的文字、建議文字與會受影響的測試。只寫規格，不改程式。

限制同 `/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-coverage-20261231-rel-pm.md`。

## Reply

### 合併

commit `aae89d35f`（只改 `docs/usage.md`）。逐段判定：`handoff/USAGE-merge-20261231/merge-usage.md`（DUP 54、MOVE 34／13 單元、DROP 8、SKIP 0）。

**搬入：** EnterPlanMode 與 `/plan` 行為；managed `sandbox` 合併與專案層鎖定、skills／context／checkpoint 鍵清單；`auto-mode reset` 提示；`--tools`／`--restricted` 細節；markdown 元素表與顏色；工具呼叫顯示細節；`tool_progress` 欄位；訊息與底部區規則；歷史截斷提示；git 唯讀命令免詢問。原本指向副本的三個連結已換成內容。
另改一句相反敘述：「allow 清單點名的內建工具會一併開放」→「`--allowed-tools` 不會新增工具」（依 `agent.rs` 工具登記處，靜態判讀，未實跑）。

**捨棄：** 版本驗收狀態（過期）；`-p` 把計畫當輸出（-p 不提供該工具）；兩個未實作設定鍵（無原始碼依據）；「字串內 `#` 不算註解」（D-310 Pending）；歷史預算預設 32,000（現不限制）；舊自動壓縮行為兩項（已改為模型摘要）；`CLAUDE_CODE_RETRY_WATCHDOG`（程式沒有讀）。

搬入內容以子代理的原始碼證據為準，rel-pm 未逐項複核。

### 副本未改（步驟 2，請 lead 裁決）

下列驗收腳本讀取 `oh-my-moda/docs/usage.md`：

| 腳本 | 讀法 | 改成指引後 |
|---|---|---|
| `tests/acceptance/REBRAND-oh-my-jet-1.sh:84-88` | 部署版副本須含 `oh my jet`，否則 FAIL | 指引含 `oh my jet` 即通過 |
| `tests/acceptance/D-204.sh:39-40` | 副本不得含 `/compact` | 指引不寫即通過 |
| `tests/acceptance/D-242.sh:300-301` | 只列附註，不計判定 | 不影響 |
| `tests/acceptance/D-064.sh:194-197` | 只印資訊 | 不影響 |

（`D-201.sh:284` 為 skip 說明文字。）CI 與 cargo 測試沒有讀副本。建議照改，指引寫：`# oh my jet 使用指南` 加一行「本檔不再維護，正本在 repo 根的 `docs/usage.md`。」

### 改到副本的分支（步驟 4）

開著的 PR 與 worktree 未提交改動：沒有。只有 12-23 以前的舊分支（backport、release、prep、`SA-210-swe-20261952`）。

### D-355、D-357 修正規格

`handoff/USAGE-merge-20261231/spec-d355-d357.md`，共 15 項，含現文、建議文字、受影響測試、行數上限與分支重疊。重點：
- 必改測試：`commands/vim/tests.rs:67,76`。
- `ommd vim` 另有兩個同類問題（輸出多印反斜線、`vim_insert_mode_remaps` 鍵名錯），已納入。
- `context` MODE 改選填屬行為改動，建議另開，請 pm 裁決。
- 規格中 `docs/usage.md:772` 在本次合併後是第 784 行。
- `/help` 的 `/resume` 說明行需實作者核對後定稿。

**完成：** 2026-12-31 rel-pm（副本改指引待裁決）

### Lead 裁決（2026-12-31）：副本改成指引

照建議改：`oh-my-moda/docs/usage.md` 只留標題 `# oh my jet 使用指南` 與一行「本檔不再維護，正本在 repo 根目錄的 `docs/usage.md`。」改完後核對 `REBRAND-oh-my-jet-1.sh:84-88` 與 `D-204.sh:39-40` 的判斷條件仍會通過，並寫進 Reply。

D-355、D-357 的規格收到。`context` MODE 改選填不放進這一批，由 pm 裁決是否另開。

### rel-pm：副本已改（2026-12-31）

commit `19b6de6c0`（只含 `oh-my-moda/docs/usage.md`，342 行改動後為標題加一行指引）。
- `REBRAND-oh-my-jet-1.sh:84-88`：以其 `JET='oh[ -]my[ -]jet'` 對新檔 `grep -ciE` 得 1（>0），條件通過。它讀的是部署 tag 的版本，下次出版前讀到的仍是舊內容（舊版本的結果不受本次改動影響）。
- `D-204.sh:39-40`：`/compact` 命中 0，條件通過。
- 只核對上述兩個判斷條件，沒有執行整支腳本。
