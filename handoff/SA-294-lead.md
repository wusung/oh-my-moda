**Task ID:** SA-294（`/code-review` 基礎指令，`/review` 別名；REQ-276，P1／L）
**From:** lead（PM 排序 2026-12-20：SA-294 → SA-119／SA-271，後兩者等 SA-294 合入 main 再派）
**To:** lead（待派單：swe 名額空出時從 main 開 `SA-294-swe-<next_n>`，以本單 Scope／裁決寫派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-294-swe-<n>.md`）
**需求正本：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-276-code-review-command.md`，以 **422d85b14** 版為準（FR-276-01～13、NFR-276-01～05、AC-276-01～12；FR-276-06 low～xhigh 預設隱藏 Nit／Pre-existing、max 全顯示；AC-276-07 以 medium 驗；AC-276-12 max 不加旗標全顯示）

**PM 裁決（照用）：**
- OQ-2：預設隱藏 `Nit`／`Pre-existing` 對所有 moda 模型套用；**level=max 時全部顯示**（對齊 CC）。`--include-nits`／`--include-pre-existing` 在 max 以下才有作用。

**lead 裁決 OQ-1（effort 等級 → 審查深度；以可測為準）：**

| level | 審查 subagent | 驗證輪 | 預設 `--max-findings` | Nit／Pre-existing |
|---|---|---|---|---|
| low | 1（correctness＋CLAUDE.md 合併） | 無 | 5 | 隱藏 |
| medium（首次預設） | 1 | 無 | 10 | 隱藏 |
| high | 1 | 1 輪（逐筆驗證，剔除不成立者） | 15 | 隱藏 |
| xhigh | 3 並行（correctness、CLAUDE.md、security） | 1 輪 | 25 | 隱藏 |
| max | 3 並行 | 1 輪 | all | 全顯示 |

- 對應表放在獨立模組常數（例：`code_review/level.rs` 的 `fn plan(level) -> ReviewPlan { reviewers, verify, max_findings, show_minor }`），單元測試逐 level 斷言 ReviewPlan 欄位（AC 可測點）。
- 不做 subagent 數量以外的「深度」差異（不調 temperature、不改模型）；`--max-findings <n>` 覆寫預設值。

**Scope／技術做法：**
- 資料結構沿用 `crates/oh-my-moda-agent/src/code_review.rs`（Severity／Finding 等），不另造平行實作；新增邏輯開子模組檔（target 解析、level 計畫、輸出格式各一檔），`code_review.rs` 本身 ≤ 800 行。
- 指令本體獨立檔，在斜線命令清單（`crates/oh-my-moda-agent/src/slash_commands.rs` 的清單）依字母序加一行；`/review` 別名同清單一行。
- 未提交變更不納入（FR-276-03）；`plus uncommitted changes` 才納入。
- `gh`／`glab` 呼叫以可注入的 PATH 假執行檔測試（AC-276-04、AC-276-08）。
- `/code-review ultra`：輸出「雲端審查未支援（REQ-060）」並非零結束本命令。
- `--stack`、`REVIEW.md` 不在本單（SA-271、SA-119）。

## Reply

**Done：** 2026-12-20 04:20 已派 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-294-swe-20261894.md（swe-20261894，tab wD:t23N，pane wD:p25E，worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-294-swe-20261894 從 main 993c80283；`herdr agent prompt` exit=0，狀態 working）。
