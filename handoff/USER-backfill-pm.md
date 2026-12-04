**Task ID:** USER-backfill
**From:** coordinator
**To:** pm
**Assignee:** pm（wD:pW）
**Background:** 依 AGENTS.md §4.2 A（使用者 2026-12-04 核准，CMMI REQM），所有需求必須先登錄 backlog。2026-12-04 有三個使用者需求被 coordinator 直接派給 lead／sa、沒有進 backlog，現在補登。backlog 已由 coordinator 機械式加上 `Source` 欄（ID 之後；SA-* 填 sa、T-* 填 internal）。
**Scope:** 在 backlog 新增 3 列；不改其他列。
**Acceptance Criteria:**
1. `rg -n '^\| (FIX-odda|RENAME-moda|README) \|' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 輸出 3 列，Source 與狀態如下表
2. commit 只含 backlog.md（AGENTS.md §4.1 B.7）

| ID | Source | Item | Status | Notes（照抄） |
|---|---|---|---|---|
| FIX-odda | user | 整併 oh-my-odda 與根目錄 docs/requirements/sa 至 oh-my-moda/docs/requirements/sa | Done | 使用者 2026-12-04「oh-my-odda 是不是打錯了，應該都是 oh-my-moda」；coordinator 實測 `git ls-files oh-my-odda docs/requirements/sa` = 0；commit 6162df2。交接單 handoff/FIX-odda-sa.md |
| RENAME-moda | change | 專案全面更名為 oh-my-moda、CLI 更名為 ommd | Pending-Impact | 使用者 2026-12-04「都是 moda，沒有名變體」「oh-my-moda，簡稱 ommd，把 cli 也改名」。變更控制 §4.2 B：等 lead 寫 handoff/RENAME-moda-impact.md 後由 PM 排序改 Pending。決策與驗收見 handoff/RENAME-moda-lead.md |
| README | user | repo 根目錄 README.md（GitHub 首頁） | Pending | 使用者 2026-12-04「讓 lead 幫忙協調寫 README.md」。驗收見 handoff/README-lead.md；與 RENAME-moda 的先後由 PM 依 lead 影響評估決定 |

**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`（確認表頭是 `| ID | Source | Item | Status | Priority | Work Stream | Notes |`）。
2. Edit 同檔：old_string 從步驟 1 的 Read 輸出逐字複製表格最後一列（整行），new_string = 該行＋換行＋上表 3 列（依表頭 7 欄排，Priority 由你決定，Work Stream 填 lead）。
3. Bash：`rg -n '^\| (FIX-odda|RENAME-moda|README) \|' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`，貼真實輸出（必須 3 列）。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "Backlog: 補登使用者需求 FIX-odda/RENAME-moda/README（§4.2 A）" -- oh-my-moda/docs/requirements/backlog.md && git -C /home/ubuntu/Workspace/oh-my-moda log -1 --stat`，貼真實輸出。
5. Bash：`herdr agent prompt wD:pT "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-impact-lead.md"`，貼回傳 JSON。
**Notes:** 第一步先 Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md（§4.2 為新增），Received 回覆附 hash 與行數。之後 coordinator 的使用者需求都會以 `handoff/<ID>-pm.md` 送你。不要載入任何 skill；不 prompt 自己。
