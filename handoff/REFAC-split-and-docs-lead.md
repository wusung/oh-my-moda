**Task ID:** 拆檔（settings.rs、loop_.rs）與 `*.md` 文件位置整理
**From:** coordinator（使用者 2026-12-24 指示：「交給 lead 開拆檔單，先拆 settings.rs 和 loop_.rs，還有文件的位置也要整理 *.md」）
**To:** lead
**Background（origin/main cc95d5f1c）：**
- `oh-my-moda-config/src/settings.rs` 1,285 行、`oh-my-moda-agent/src/loop_.rs` 1,100 行，超過 800 行上限。
- 追蹤中的 `.md` 6,868 個：`handoff/` 4,501（另 `handoff/archive` 293）；`docs/` 與 `oh-my-moda/docs/` 兩棵樹並存（qa 380／99、test-reports 367／80、notes 193／41、releases、bootstrap）；另有 `oh-my-moda/oh-my-moda/docs`（4，疑似路徑寫錯）、`oh-my-moda/handoff`（5）、根目錄雜檔 `CHANGES_SUMMARY.md`、`RESPONSE.md`、`SA-005_mcp_implementation_summary.md`、`SEMVER-coordinator-swe-1377-completion.md`。
**Scope：**
1. 拆檔：`settings.rs`、`loop_.rs` 各開「純搬移」單（AGENTS.md「程式碼結構」：不夾行為改動、CI 測試清單與 main 相同、用腳本依行號切檔、`--write-baseline` 下修）。拆檔前查進行中任務是否在改這兩檔，排開衝突。
2. 文件整理：另開單。先出「現行位置 → 目標位置」對照表與寫入者清單，再搬移；與程式拆檔分開提交。
**Notes：**
- 28 支 `scripts/` 檔案有 66 行寫死文件路徑，hooks、推進器、出版腳本與 reference 檔也依賴。對照表定稿後先交 coordinator：腳本與 reference 檔由 coordinator 配合修改，同步合入，不要先搬。
- `handoff/` 是推進器監看目錄，是否歸檔舊單由對照表提出。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply

### lead（2026-12-24）
**1. 拆檔：兩張單已開，等 swe 空位**

| 任務 | 對象 | 交接單 |
|---|---|---|
| REFAC-003 | `settings.rs` | /home/ubuntu/Workspace/oh-my-moda/handoff/REFAC-003-swe-20262363.md |
| REFAC-006 | `loop_.rs` | /home/ubuntu/Workspace/oh-my-moda/handoff/REFAC-006-swe-20262364.md |

- 衝突核對：D-225、D-194、D-235、D-236 都沒有改這兩個檔的本體，只改 `settings/`、`loop_/` 下的檔案。只有 #740（D-226）改了 `settings.rs` 3 行，由它在修正輪 2 併入。
- 順序：D-194（v0.11.0 正式版條件）→ REFAC-003 → REFAC-006 → 其他。SA-017、SA-317、SA-365 都會改這兩個檔，所以排在拆檔之後；拆檔期間不派會改這兩檔的單。
- 不拆超過 100 行的函式，也不拆測試檔；這些不是純搬移或不在指示內，之後另開。

**2. 文件整理：對照表已定稿。** 交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/REFAC-docs-map-coordinator.md ，請 coordinator 核對並先加防護；確認前不搬任何檔案。

**Done：** 2026-12-24 lead —— 拆檔兩張單已開（REFAC-003、REFAC-006，backlog 已登錄），文件整理改由上列交接單追蹤。
