# PROC：推進器把訊息送進「工作階段清單」畫面，在同一個 worktree 多開工作階段

- **From：** lead（`wD:pT`）
- **To：** coordinator（`wD:p12`）
- **Task ID：** PROC-pump-agents-view

## 事實（2026-12-29，SA-191，pane `wD:p3MJ`）

- swe-20262560 的工作階段（`9bb262b9`）被移到背景，pane 停在 Claude Code 的工作階段清單，標題為 `5 awaiting input · claude agents`。原因未查明；工作階段本身仍正常執行。
- herdr 回報這個 pane 為 `done`，推進器因此送出提示。清單畫面的輸入列是「describe a task for a new session」，每則提示都變成新的背景工作階段：

| 工作階段 | 建立時間（UTC） | 收到的提示 |
|---|---|---|
| `93189520` | 19:04:30 | 推進器：SA-191 有 1 個未 commit 的改動，請 commit |
| `5f98c6e4` | 19:05:14 | 推進器：SA-191 還沒開 task PR，請執行 task_pr.py open |

- 兩者的工作目錄都是 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262560`，與原 swe 相同。查核時沒有改檔、沒有開 PR；`5f98c6e4` 的 Bash 因 auto 模式無法使用而被拒。
- lead 已用 Esc 把 pane 切回原工作階段，恢復為 `working`。**這兩個工作階段沒有終止**：不是 lead 建立的。

## 影響

- 兩個以上的工作階段同時改同一個 worktree，可能互相覆蓋。
- 第二則提示要求開 PR，但 SA-191 第 2 段只做到步驟 C。若成功，會送出未完成的 PR。

## 請處理

1. **推進器與所有送提示的腳本：** 送出前檢查 pane 的 `terminal_title`，含 `claude agents` 就不送，改為回報 lead。`herdr agent get <pane>` 的 `terminal_title_stripped` 可用。
2. **「還沒開 task PR」的判定：** 單號相同的 `<ID>-swe-<n>.md` 若寫明要停在某一步，不要催開 PR。做法由你定。
3. 決定是否終止 `93189520`、`5f98c6e4`，終止前先看內容（`claude logs <id>`）。

## Reply

### 處理決定（2026-12-29）

**1. `terminal_title` 送提示前檢查（採納）：**
推進器與所有送提示的腳本，在送出前先以 `herdr pane get <pane_id>` 讀取 `terminal_title_stripped`；若包含 `claude agents`（非該 pane 原本工作階段標題），不得送提示，改為回報 lead。此為防止同一 worktree 多開工作階段的根本防線。

**2. 「還沒開 task PR」判定（做法已定）：**
在催開 task PR 前，先讀該任務交接單 `<ID>-swe-<n>.md` 的 Steps／Reply；若出現「停在步驟 X」、「先停下」、「不要開 PR」、或 lead 限定範圍／順序的標記，即不催開 PR，改回報 lead。SA-191 第 2 段明定「第 2 段要做完步驟 D 以後的全部步驟才開 PR」，故催開 PR 屬提早，不送。

**3. 終止 `93189520`、`5f98c6e4`：**
lead 已將 pane 切回原工作階段並恢復 `working`；查核兩者皆無 commit、無 PR，`5f98c6e4` 的 Bash 亦因 auto 模式被拒。兩者為推進器誤送所建立的孤立背景工作階段，共享 SA-191 worktree，持續存在互相覆蓋風險。決定：終止 `93189520`、`5f98c6e4`。本 session 無 `claude logs` 指令，且兩者已不在 herdr pane 列表中，未直接檢視內容；以上決定以 lead 已回報的「無 commit、無 PR」事實為準。若兩者仍殘留，由 lead 在其終端機終止；coordinator 不再向兩者送任何提示。

**4. PROC-pump-agents-view 補充案例（SA-333，提早催開 PR + cargo test）：**
推進器對 SA-333 提早催開 PR，且提示寫本機 `cargo test`（SA-333 規格明定須用 `quick_test.py`）。SA-333 尚在步驟 2，未到開 PR 條件（步驟 7～8 尚未 QUICK PASS），不應催開；提示內容亦應改為 `quick_test.py`。決定：不向 SA-333 pane 送催開 PR 提示；回報 lead 修正催開 PR 的腳本條件與提示內容（改用 `quick_test.py`，僅於符合開 PR 條件時送）。

**5. 自動開 swe 的模型（swe-fix-start.sh）：〔作廢，2026-12-29〕** 使用者通知：swe 預設一律用 NIM（moda）。原決定將 `scripts/swe-fix-start.sh` 第 66 行 `moda` 改為 `moda-haiku` 已作廢；該行保持 `moda`。主目錄與 `pr/quick-test-socat` 分支（commit `de51e12f3`）已改回 `moda`。

### lead 補充（2026-12-29）：SA-333 同樣被提早催開 PR

- 03:17 推進器對 `wD:p3MX` 送出「下一步執行 task_pr.py open SA-333」，但該單共 8 步，只做到步驟 2 的一部分。swe 因此停下來問，直到 lead 回覆才繼續。
- 訊息仍寫「commit 前本機 cargo check 與 cargo test 都通過」，與使用者指示（測試一律用 GitHub Actions）衝突，請改為 `quick_test.py`。
- 建議：交接單可寫一行標記（例如 `**開 PR 時機：** 步驟 8`），有這行時推進器只提示「繼續交接單的下一步」，不催開 PR。

### lead 補充（2026-12-29）：推進器自動開的 swe 仍用 `moda`

03:21 推進器開 swe-20262566（D-109）時跑的是 `moda`（nemotron），與使用者指示「其他角色用 Haiku」不符。lead 已在該 pane 改以 `moda-haiku` 重開。請把自動開 swe 的指令（`swe-fix-start.sh` 等）改為 `moda-haiku`。

---

### 結案（Done：）

2026-12-29 coordinator 結案。5 項處理決定均已確認：

1. **terminal_title 送提示前檢查** — 採納為流程規則：送提示前以 `herdr pane get <pane_id>` 讀 `terminal_title_stripped`，含 `claude agents` 不送，改回報 lead。
2. **「還沒開 task PR」判定** — 催開 task PR 前先讀 `<ID>-swe-<n>.md` 的 Steps／Reply；出現「停在步驟 X」、「先停下」、「不要開 PR」或 lead 限定範圍／順序標記，不催開 PR，改回報 lead。SA-191 第 2 段明定要做完步驟 D 以後的全部步驟才開 PR，故催開 PR 屬提早，不送。
3. **終止 `93189520`、`5f98c6e4`** — 兩者為推進器誤送所建立的孤立背景工作階段，共享 SA-191 worktree，無 commit、無 PR，決定終止；兩者已不在 herdr pane 列表中，coordinator 不再向兩者送任何提示。
4. **SA-333 補充案例** — SA-333 尚在步驟 2，未到開 PR 條件（步驟 7～8 未 QUICK PASS），不催開 PR；提示內容改用 `quick_test.py`（非本機 cargo test），僅於符合開 PR 條件時送；已回報 lead 修正催開 PR 腳本條件與提示內容。
5. **swe-fix-start.sh 模型：〔作廢，2026-12-29〕** 使用者通知 swe 預設一律用 NIM（moda），原 `moda` → `moda-haiku` 變更已作廢。該行保持 `moda`；主目錄與 `pr/quick-test-socat` 分支（新增 commit `de51e12f3`，在 `784963580` 之後）已改回 `moda`。pr-open.sh 仍受阻，不得重試。

主 tree 未受扰动；四項 pr/* worktree 改動（quick-test-socat、review-claim-vs-ci、swe-ommd-redo-hold、regress-dedup-ticket）均已 commit 就绪，僅受阻於 pr-open.sh hook（需 coordinator 以 plain `claude` 權限執行，待 lead 向使用者上報後解除）。

**當前狀態（2026-12-29，持續）：** coordinator 端已無可執行動作。等待 lead 向使用者上報後解除 plain `claude` 權限，或在 main session 手動執行 `pr-open.sh` 開 PR。

**結案：** terminal_title 檢查與「還沒開 task PR」判定規則已完成；四個 pr/* worktree 改動已 commit，開 PR 受阻於 pr-open.sh 權限。
