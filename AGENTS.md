# AGENTS Workflow for oh-my-moda

This document describes the workflow for setting up and running agents across multiple Herdr tabs for different roles, as well as sharing reusable agent skills/scripts in the repository.

## Status

- 各角色 tab 以 **moda CLI** 執行；`ommd` 已可自舉（BOOT-1～4 Done），目前只在 **swe-ommd** tab 試跑。
- **swe-ommd**：常駐一個，以 ommd 執行，不佔 swe 名額、完工不關 tab。moda 的 swe-N 上限 3。
  - **開工**：每個任務由 lead 從 main 建 worktree `<TaskID>-swe-ommd`，再執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh <worktree> <user|auto>`（第一次開 tab，之後在同一個 tab 換 worktree 重啟 ommd；權限模式由 lead 決定），交接單 `handoff/<TaskID>-swe-ommd.md`。腳本只接受 `oh-my-moda-wt/<TaskID>-swe-ommd` worktree（不在 main 主 tree 開工）。
  - **送訊息**：ommd 不被 herdr 辨識為 agent，送訊息用 `herdr pane send-text <pane> "<訊息>" && herdr pane send-keys <pane> enter`；推進器／巡邏以 `docs/coordination/.ommd-tab-swe-ommd` 辨識並看畫面判斷狀態。
  - **換版**：新版 ommd 部署 PASS 時，`deploy-ommd.sh` 自動執行 `scripts/swe-ommd-reload.sh`——swe-ommd 不論是否正在工作都直接換版（工作中以 Ctrl+C 結束，已完成的步驟保留在 session），以同一個 session id 重啟新版並提示從中斷處繼續（pump 規則 12 備援），lead 不必手動處理。
  - **只是試跑，成果不進系統**：swe-ommd 的任務不算進度、可能做不完；lead 挑任務給它試跑（可以是 swe-N 正在做或已完成的任務），任務本身仍由 swe-N 負責。swe-ommd 只改自己的 `<TaskID>-swe-ommd` worktree、cargo check、commit 到自己的分支；**不寫合併單、不進批次、不改 backlog／changelog、不通知 platform**（推進器把 `*-swe-ommd` 的合併單判為 trial，不進批次）。
  - **閒置處理**：ommd 閒置 10 分鐘即視為該次試跑結束：推進器推監控 pane 依 `handoff/OMMD-WATCH-monitor.md`「閒置處理」記錄結果，**有新版就換版（`swe-ommd-reload.sh`）後同一任務再跑一次，沒有新版就由監控 pane 自行派下一個試跑任務**；沒有監控 pane 時才推 lead。
  - **一律用 ommd 跑**：該 tab 用來驗證 ommd 的結果，不得在其第一個 pane 改跑 moda；要用 moda 的任務另開 swe-N。推進器規則 12b（`scripts/swe-ommd-ensure.sh`）在該 pane 被改跑 moda 時於閒置後換回 ommd、ommd 結束回到 shell 時以原 session 重啟（30 分鐘最多 3 次，超過交 lead 查 ommd 缺陷）。
  - **監控 pane**：swe-ommd tab 另有監控 pane（`scripts/ommd-watch-start.sh <pane>`，handoff/OMMD-WATCH-monitor.md），把 swe-ommd 遇到的問題交 pm／lead。

## 產品原則與共通規則

- **對標 Claude Code**：ommd 與 Claude Code 行為不一致時，一律以 Claude Code 為目標，包括參數、預設互動、`-p` 語意、斜線命令、設定位置。既有 REQ 或實作與 Claude Code 衝突時，視為缺口。例外只限 moda 平台本身的需要（例：模型清單來自 moda 端點、moda 所有模型可選），須記錄理由並經 PM 核准。
- **需求與技術細節由 PM／Lead 自行決定，不問使用者**：需求範圍、開放問題（OQ）、相容策略、排序 → PM 裁決；技術做法、檔案處置、還原與否、gitignore、測試方式 → Lead 裁決。決定與理由寫在交接單 Reply 區，不列「待使用者裁決」。只有權限、破壞性且不可逆的操作（刪除使用者資料、改寫歷史、碰遠端）、資源上限、合約成本才上報使用者。
- **模型由使用者決定**：各角色不以「換模型」作為解法上報。遇到幻覺時，用事實核對、拆小任務、每步附輸出處理。
- **報告不可盡信**：宣稱 PASS 不等於完成。部署與驗收一律以原始碼、`cargo test` 實跑、已部署執行檔實測為準。事件紀錄見 `tasks/evidence-history.md`。
- **憑證**：不讀取、不印出、不傳遞 `~/.config/litellm-moda/master_key` 與 `~/.config/claude-oauth/*`；程式碼、測試、log 不得含金鑰。
- **changelog 只由 PM 寫，開 WT 改完直接 merge 進 main、不跑其他流程**：PM 從 main 開 `changelog-<部署hash>` worktree，只改其中的 `docs/changelog.md`，commit 後在主 tree `git merge --ff-only changelog-<部署hash>`，再移除 worktree 與分支；不經 platform 批次、不經 integrate.sh。其他角色不得修改 changelog（PreToolUse hook `edit-guard.sh` 擋下；主 tree 的 merge 只放行 PM 的 changelog-* 分支，`git-guard.sh`）。部署 PASS 後推進器（規則 14）偵測到 changelog 沒有該部署 hash 的段落就推 PM 執行 `handoff/RELEASE-NOTES-procedure-pm.md`：寫 changelog→main commit→送 coordinator `【版本更新】`。使用方式教學 `docs/usage.md` 由 platform 寫。
- **要持續看資訊時：事件觸發為主、loop 備援，不得只用 loop**。適用所有腳本、hooks 與各角色的監看／等待：
  - 主路徑用事件：herdr `events.subscribe`（agent 狀態、tab／pane 增減）、`herdr agent wait`／`herdr pane wait-output`、herdr `pane.output_matched`、inotify（`inotifywait` 監看檔案與 git refs）。事件只負責「觸發」，處理邏輯以事實核對為準（事件可能遺漏或重複，處理須冪等）。
  - 備援 loop：間隔長（≥ 5 分鐘，例：推進器 `PUMP_FALLBACK`、巡邏 `PATROL_INTERVAL` 600 秒），只補事件漏掉的情況與時間型規則（逾時、冷卻）；不得用短間隔 `sleep` 輪詢取代事件。
  - 新增監看功能時，交付須寫明「觸發事件」與「備援間隔」兩項；只有 loop、沒有事件來源的設計退回修改（確實沒有事件可用時，在設計中寫明原因）。
  - 現行實作：`scripts/coordinator-watch.sh`（event-watch herdr／files → pump；600 秒定時備援；patrol 600 秒安全網）。
- coordinator 的工作規則見 `tasks/coordinator.md`。
- **工作流 skill**：`.claude/skills/oh-my-moda-workflow/`（SKILL.md 導覽＋reference/ 角色、流程、出版、交接、防護、自動化、腳本）。AGENTS.md 為正本；改流程時同一個 commit 一併更新 skill。

## Overview

The workflow provisions the following tabs in the current Herdr workspace (`wD`):

| Tab Label | Purpose | pane ID | Default Command |
|-----------|---------|---------|-----------------|
| lead      | Architecture, technical design, non‑functional requirements, risk, design & code quality | `wD:pT` | `moda` |
| swe-N     | Software engineering: implementation and defect fixing（只改程式碼＋`cargo check`，見 Multi-Instance Roles）。Instances are named swe-1, swe-2, …; the tab label and herdr agent name follow this pattern. pane 每次不同，查 `herdr tab list --workspace wD`。建立方式見 Git Worktree §2（cwd 為該任務 worktree），取回應中的 pane ID 後執行 `herdr pane run <pane_id> \"moda\"`。 | 每次不同 | `moda` |
| pm        | Proposal owner: writing proposals | `wD:pW` | `moda` |
| platform  | Platform / deploy / ops: environment, CI/CD, configuration, version baseline, deployment, rollback, monitoring, backup/restore, incident handling | `wD:pZ` | `moda` |
| qa        | 單一 tab，非常駐：自舉測試、使用方式實測、依 SA REQ 驗收測試（見 §6） | 每次不同 | `moda` |
| review    | 單一 tab，非常駐：只讀審查批次 PR，判定寫回 `handoff/PR-<n>-review.md`；推進器規則 10b 以 `scripts/review-start.sh` 開（cwd＝`docs/coordination/.review/PR-<n>/` 審查資料）、10c 判定後關 tab；沒有 Bash、不重啟、不佔 swe 名額、不需回報 AGENTS.md hash（見 Git Worktree §4） | 每次不同 | `env OMMD_AGENT_ROLE=review moda --setting-sources user --disallowedTools Bash,…` |
| sa        | 系統分析，持續分析 Claude Code 功能並撰寫需求 | `wD:p18` | `moda` |
| triage    | 擋部署的缺陷分診（決策權同 lead）：RELEASE／DEPLOY 失敗（含 DEVELOP-TEST／INTEGRATE 失敗單）、verify-fail 收斂、合併衝突、批次 PR 的 `PR FAIL`、ommd 缺陷；修好不交還 lead。常設程序 `handoff/TRIAGE-procedure.md` | `wD:pF8` | `moda` |
| coordinator | 資源與流程：開關 tab、處理卡住的 agent、hooks／腳本維護、轉達【上報使用者】；使用者需求由使用者直接找 PM／SA／Lead（§4.3），coordinator 不在需求路徑上；不讀不改程式碼 | `wD:p12` | Claude Code |
| (existing) | Default Claude Code agent (already running) | `wD:pN` | (pre‑existing) |

test-N 與 qa-N 多實例不使用；單一的 `qa` tab 見上表。

## Decision Making vs Implementation

- **Lead (Architecture Lead)** is responsible for **decisions**: approving technical designs, standards, tool frameworks, and overall architectural direction.
- **Implementation** is carried out by the respective specialist roles:
  - **SWE** (Software Engineer): implements features, writes unit tests, performs peer review, fixes defects, maintains necessary documentation (changelog 只由 PM 在 main 寫).
  - **Test** (Test Engineer): plans and executes testing, manages defects, provides test results, quality risk assessments, and acceptance support.
  - **Platform** (Platform/Deploy/Ops Engineer): maintains environments, CI/CD, configurations, version baselines; executes deployments and rollbacks; handles monitoring, backup/restore, and incident handling.
  - **QA** (Process and Quality Assurance Lead): maintains processes and templates; objectively audits processes and outputs; tracks non‑conformities, improvements, and training needs.

The lead ensures that all implementation adheres to the decided architecture and standards.

## Role Handoff Interfaces

### Multi-Instance Roles (swe)
1. **swe-N 只改程式碼＋`cargo check`，合併、合併後測試與 QA 由 platform 做**。swe 為唯一多實例角色：swe-N（N 為全域遞增編號），同時存在上限 3。tab label 與 herdr agent name 相同。按任務需要建立，不預先開滿；達上限時排隊。pm、platform、sa、coordinator 為單一實例。
2. 一個實例同一時間只處理一個 Task ID。生命週期：改 code＋`cargo check` → commit → 交合併單 → **推進器立即關 tab**（不等批次結果；worktree／分支保留給 platform）。合併後測試沒過（verify-fail）→ 推進器以 `scripts/swe-fix-start.sh <TaskID>` **開新 dev-N**，沿用原分支與 worktree，交接單 `handoff/<TaskID>-swe-N.md`；修完重交合併單、同樣交單即關 tab。swe 名額滿時排隊到有空位。verify-fail 檔內有 `**暫停：** <理由>` 行時推進器不開 dev-N（coordinator／triage 收斂用；刪除該行即恢復）。
   - **Redo 專用 dev**：backlog 有 Redo 時保留一個 swe 名額，保證 Redo 有人處理；推進器規則 3 在沒有 swe 做 Redo 時以 `scripts/swe-redo-start.sh` 依 backlog 順序取第一個未處理的 Redo，從 main 開 worktree `<TaskID>-swe-N` 與 tab，交接單附退回原因（驗收檔、稽核紀錄、backlog Notes）；一次一個，交出合併單關 tab 後再開下一個。lead 只派 Pending，最多到 CAP−1 個 swe。
   - **退回分類**：verify-fail（platform 批次驗證寫，或 pr-merge.sh 依 review agent 的逐任務 FAIL 清單寫／追加）與驗收 FAIL（PM 判定）都要標 `**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`。實作缺陷 → 推進器直接開 dev-N；需求待釐清 → 推進器先推 PM 執行 `handoff/CLARIFY-procedure-pm.md`（需要改 REQ 時協同 SA），退回檔出現 `**釐清完成：**` 行後才派 dev-N，並把結論寫進 dev 交接單；結論為「不需重派」則不派。dev 不實作退回檔註明屬其他任務的條件。
3. 測試與 QA 由 platform 在合併時執行，並留下可稽核的證據檔（見 Git Worktree §4）；無證據檔視同未測。原 swe-N 中斷，或 platform 驗證 FAIL 退回時，lead 指派新 swe-N 接續同一個分支與 worktree，並附原 Task ID 與分支名。
建立指令範例：`herdr tab create --workspace wD --label swe-N --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda`，再 `herdr pane run <pane_id> moda`（pane_id 取自 JSON 回應）。

### Git Worktree Isolation（swe）、批次驗證（platform）與出版（main 主幹＋release 分支）
採 **main 主幹**（程式碼＋文件）；出版前先定版號，每個版號在第一個候選版時從 main 切一次 **release 分支**，之後該版號的修正以 cherry-pick 從 main 拉進該分支（branch for release）；版本標記用 semver pre-release：**候選版 `vX.Y.Z-rc.N`**（測試通過、已部署）、**正式版 `vX.Y.Z`**（qa 回歸整版通過，對外版本）。develop（`/home/ubuntu/Workspace/oh-my-moda-wt/develop`）凍結唯讀，不開分支、不合入。dev-N 只改 code＋`cargo check`，合併後測試與 QA 由 platform 做。

```mermaid
flowchart LR
  A[swe-N worktree<br/>從 main 開分支<br/>改 code＋cargo check] -->|handoff/TaskID-merge-platform.md| Q[待驗證合併單]
  Q -->|推進器收集<br/>開 BATCH-id-platform.md| P[platform 批次<br/>從 main 切 batch worktree<br/>merge-guard＋合併＋build＋test＋驗收]
  P -->|沒過的任務<br/>合入前擋下| L1[TaskID-verify-fail.md<br/>dev-N 在原分支修，下一輪再驗]
  P -->|通過的任務<br/>batch-done.sh → GitHub PR| RV{review tab<br/>review-start.sh<br/>只讀審查 PR head}
  RV -->|PASS 或使用者 Merge<br/>推進器背景 batch-done.sh<br/>merge commit 合併| M[main 主幹]
  RV -->|FAIL 逐任務清單<br/>pr-merge.sh 寫 verify-fail<br/>batch-abandon.sh 撤下| L1
  RV -->|使用者 Close／Request changes／label<br/>或清單無法採用| PMR[PR-n-review-fail-pm.md<br/>PM 逐任務裁決]
  PMR -->|裁決完成<br/>batch-abandon.sh| L1
  M -->|開放線 rc.1：切一次<br/>只 revert 計畫排除的任務| R[release/vX.Y.Z<br/>build＋test --no-fail-fast]
  M -->|rc.N≥2：屬於本線的修正<br/>cherry-pick -x -m 1| R
  R -->|PASS| C[部署候選版<br/>tag vX.Y.Z-rc.N]
  C -.->|下一個 rc 的基底| R
  R -->|FAIL| T[RELEASE-fail-…-triage.md<br/>卡出版，triage 優先]
  C --> QA{回歸 regress-acceptance.sh<br/>＋本版任務皆已驗收判定}
  QA -->|依序，最舊的線先<br/>release.sh --promote| F[同一 commit 打正式版 vX.Y.Z<br/>對外版本；其餘線不重切]
  QA -->|新失敗| T2[REGRESS-…-triage.md<br/>修正後出 rc.N+1]
  F -->|用戶回報缺陷<br/>修正先進 main| HF[hotfix/vX.Y.Z+1<br/>cherry-pick → rc → 正式版]
```

1. swe-N 一律在自己的 git worktree 工作，**不得修改主 working tree**（`/home/ubuntu/Workspace/oh-my-moda`）、release worktree（`oh-my-moda-wt/release-v*`）與凍結的 develop worktree。**swe 不合併、不跑測試、不寫測試報告與 QA**；main 的程式碼只由 `scripts/batch-done.sh` 合入。
2. 開工第一步：由 lead 從 **main** 建立 worktree 與分支（命名 `<TaskID>-<label>`），再以該 worktree 為 cwd 開 swe tab（`herdr tab create --cwd /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label>/oh-my-moda`）：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <TaskID>-<label> /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label> main
   ```
   （從 develop 開分支會被 git-guard 擋下。）Received 回覆須附 worktree 路徑與分支名。commit 訊息必含 Task ID（出版與稽核以此辨識任務）。編輯一律用 worktree 下的絕對路徑（edit-guard 會擋下主 tree 的程式碼）。CLI 程式碼在 `oh-my-moda/crates/oh-my-moda-cli/src/main.rs`；`oh-my-moda/main.rs` 不屬任何 crate、不會被編譯（path-typo-guard 擋寫入）；backlog 正本只有 `oh-my-moda/docs/requirements/backlog.md`（根目錄 `docs/requirements/` 被擋）。
3. **swe-N 的工作：改程式碼（含單元測試程式碼）→ `cargo check --workspace` 通過 → commit 到自己的分支 → 寫合併單 → 交 platform**：
   - `cargo check --workspace` 失敗就修到通過；不跑 `cargo build`／`cargo test`（交給 platform）。
   - 合併單 `handoff/<TaskID>-merge-platform.md`（絕對路徑），內容：Task ID、分支名、worktree 路徑、原交接單路徑、`cargo check` 最後 5 行真實輸出、`git -C <worktree> log --oneline main..HEAD`、改了哪些檔與原因、驗收條件（從交接單複製）。
   - **不 prompt platform**：合併單由推進器收集，定期開批次（第 4 點）。寫完合併單本輪結束：不改分支、不移除 worktree、不刪分支（platform 要用）；推進器隨即關 tab（見 Multi-Instance 第 2 點）。
4. **platform 批次驗證**：platform 不逐一測單一分支，而是收集一段時間的合併單一起測試；有問題回饋，沒問題就接下一輪。
   - **開一輪**：推進器（規則 10）在「沒有進行中的批次」且「有待驗證的合併單」時，以下**任一成立**就開始：①最舊一張已等 10 分鐘（`BATCH_WAIT`）；②目前沒有 dev-N 在工作。寫 `handoff/BATCH-<id>-platform.md` 並推 platform。一次只有一輪。
   - **合併只由腳本做**（使用者 2026-12-08；起因：批次 20261207-1854 platform 手動合併 14 小時——自寫程式碼 commit、手動解衝突、合併訊息不合規）：基準測試前 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-merge.sh <id> --empty`（批次 worktree 設為 main），合併 `batch-merge.sh <id>`，排除失敗任務重建 `batch-merge.sh <id> --exclude <TaskID…>`（重設回 main、保留 `target/` 編譯快取）。腳本依批次單表格（只認第一個 `| Task ID |` 表格；修正分支 `DEVELOP-REGRESS-*`／`REGRESS-*`／`RELEASE-v*`／`INTEGRATE-*` 先；同一分支或 Task ID 只合一次；Task ID、分支名、合併單路徑不合格式即 FAIL）逐一跑 `merge-guard.sh`（最後一行 `GUARD FAIL` 就不合併；擋：實作寫在 crates/ 外不會被編譯的 `.rs`、程式碼任務 crates/ 無改動〔合併單 `**純文件：** 是` 例外〕、crates/ 淨刪除超過 150 行〔合併單 `**大量刪除：** <理由>` 例外〕），再以標準訊息 `git merge --no-ff --no-edit` 合併；merge-guard FAIL 或衝突 → `merge --abort`、寫／追加 `<TaskID>-verify-fail.md`（`**分類：** 實作缺陷`）、跳過；分支已在 main → SKIP；非衝突的合併錯誤 → 停止（`BATCH-MERGE FAIL`，交 triage `BATCH-<id>-merge-fail-triage.md`，不寫 verify-fail）。platform 不得自己 `git merge`、解衝突、改合併訊息或在批次分支 commit 程式碼：git hook `commit-msg` 在 `batch-*` 分支只放行腳本的合併（`OMMD_BATCH_MERGE=1`，git-guard 擋 agent 自設，也擋 `commit -n`、`commit-tree`）與只改測試報告／QA／批次報告／`usage.md` 的 commit（白名單，`scripts/lib-batch.sh`）；hook 擋不到 cherry-pick、rebase、fast-forward，**最後一道是 batch-done.sh 開 PR 前的歷史檢查**：每個合併的訊息須為標準格式、內容須等於兩個父的乾淨合併（`git merge-tree`）、來源分支須在批次單表格且只合一次，一般 commit 只能改報告（不合規 → `BATCH-DONE FAIL`）。**批次逾時**：批次分支存在且尚未開 PR（`PR NONE`）時，自批次 id 時間起算超過 3 小時（`BATCH_MAX`）→ 推進器中斷 platform（批次 worktree 有 cargo 在跑時延後，最多再 1 小時）並寫 `BATCH-<id>-timeout-triage.md` 交 triage（等 review、PR 合併後的收尾不算；純時間型規則，推進器 600 秒定時觸發）；triage 續做或 `batch-abandon.sh <id> --reason "<原因>"` 撤下（冪等：沒有 PR 也可；「已合入」以 main 歷史上有沒有該批次的合併判斷；報告已在 main 時只清殘留分支／worktree，PR 仍開著則不清、交 triage。巡邏以 `--cleanup-only` 自動清殘留；沒有報告也沒有批次單且超過 24 小時的批次分支只告警 triage）。測試一律 `cargo test --workspace --no-fail-fast`（不加時第一個失敗的 crate 就停，後面 crate 的失敗被遮住）。
   - **合入 main 前擋下失敗**：先在批次 worktree 跑一次測試記下**基準失敗**（合併前就壞的測試，不算本批任務），合併後 build＋test＋逐項驗收，此時尚未合入 main。成功的部分部署，失敗的退回。
   - **沒過 → 排除並退回**：build 失敗、基準以外的新失敗測試、驗收不符 → 判斷是哪個任務造成的，寫 `handoff/<TaskID>-verify-fail.md`（失敗項目、真實輸出、建議修正點、分類）；推進器以 `swe-fix-start.sh` 開新 dev-N 在**同一分支**修，下一輪批次再驗。platform 刪掉批次分支、**排除這些任務重建批次**，重跑直到剩下的都通過。無法歸因 → `handoff/BATCH-<id>-test-fail-triage.md` 交 triage，本批不合入。
   - **通過的任務合入 main 並出版**：寫 `docs/test-reports/<TaskID>.md` 與 `docs/qa/<TaskID>.md` commit 到批次分支，執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh <id>`：檢查批次切出後 main 的程式碼沒變（變了就 FAIL、重建批次）→ 把 main 的新文件 commit 合入批次分支 → **開 GitHub PR，review 通過才合入**（`scripts/pr-merge.sh`：先推 main、gitleaks 後推批次分支、`gh pr create`，batch-done 回 `WAIT` 等 review，platform 本輪停在這步）。
     - **PR 挑選**：同名批次分支有多個 PR 時只認 head 是本機批次 commit 祖先的 PR（OPEN 優先）。批次重建後的過期 OPEN PR 自動留言關閉；開新 PR 前遠端批次分支若不屬於本機批次就先刪除。過期 PR 已在 GitHub 合併 → `PR FAIL`（持續性）交 triage 上報使用者裁決。
     - **review agent**：PR 等 review 且目前 PR head 沒有成立的判定時，推進器規則 10b 以 `scripts/review-start.sh` 開非常駐 `review` tab：先寫開工紀錄 `docs/coordination/.review-started`（PR 編號、head、pane、時間、批次），把審查資料（改動檔案、自動檢查、各任務完整 diff）產生到 `docs/coordination/.review/PR-<n>/` 並以該目錄為 cwd，重產交接單 `handoff/PR-<n>-review.md`。review 以 `env OMMD_AGENT_ROLE=review moda --setting-sources user --disallowedTools Bash,…` 啟動：沒有 Bash，只能 Read／Grep／Glob／Edit／Write；edit-guard 只准它寫開工紀錄那個 PR 的 review 單，其他角色一律不得寫 review 單（edit-guard、path-typo-guard 擋 Edit/Write 與 shell 寫入）。判定格式：Reply 區 `**Head：** <PR head 40 位>` 下一行 `**Review：** PASS|FAIL`，FAIL 另列 `- <TaskID>｜實作缺陷|需求待釐清｜<理由>`。判定只在下列全部成立時採用：開工紀錄的 PR 與 head 相符、review 單比開工紀錄新、Reply 區（``` 區塊與 > 引用以外）Head 與 Review 各恰好一行且相鄰；否則視同沒有判定。review tab 不需回報 AGENTS.md hash（非常駐工具角色，§8.1 例外），不重啟（判定後關 tab，需要時重開）。
     - **通過**＝review agent PASS（pr-merge.sh 只留結構化留言：Head 與 PASS）、使用者在 GitHub 按 Merge（只能選 Create a merge commit；squash／rebase 會破壞 release.sh 依 `Merge branch '<TaskID>-…'` 的任務辨識，腳本偵測到即 FAIL 交 triage）、或其他帳號 Approve → 推進器規則 10b 在背景執行 `batch-done.sh`（同一批次 flock 序列化）以 `gh pr merge --merge --match-head-commit` 合併、本機 main fast-forward 到合併結果（主 tree 不做真合併；主 tree 有未提交程式碼時回 WAIT，清理後重跑沿用同一個 PR），並通知 platform 看結果做清理與後續步驟；已合入後重跑 batch-done.sh 回報 PASS（已合入）。
     - **使用者退回優先**：Close PR、Request changes 或使用者加的 label `review-fail` → 自動寫 `handoff/PR-<n>-review-fail-pm.md`（GitHub 意見與 review 判定以 > 引用），推 PM 逐任務裁決（需求面協同 SA）：修正（寫或追加 `<TaskID>-verify-fail.md`＋分類）、放行（下一輪重送）、撤下；PM 在 Reply 區最後寫 `**裁決完成：**` 後推進器以 `batch-abandon.sh` 撤下批次。
     - **review agent FAIL**：清單每行都能解析 → pr-merge.sh 加 label `review-fail`＋結構化留言（Head、FAIL、TaskID｜分類），清單內的本批任務寫 `handoff/<TaskID>-verify-fail.md`（已存在就追加 `## 重驗：PR review 退回` 段，保留暫停與釐清紀錄；review 意見以 > 引用、截斷）；分類照清單：實作缺陷 → 推進器開 swe-N 在原分支修，需求待釐清 → PM 走 CLARIFY 程序（需要改 REQ 時協同 SA）。推進器隨即以 `batch-abandon.sh` 關 PR、撤下批次並寫報告，未列出的任務下一輪重新批次；不需人工裁決。清單不在本批的 Task ID 忽略；清單有無法解析的行或沒列任務 → 改走 PM 裁決單。
     - **模式**：一般模式（batch-done.sh）推送、開 PR、合併；`--check`（推進器）不推、不開、不合併，只做冪等的自動整理（關閉過期 OPEN PR、套用 review FAIL）；`--status` 完全唯讀。
     - **失敗**：`PR FAIL` 標明持續性（過期 PR 已合併、gh 未登入等 `--check` 也會看到的原因 → 交 triage，原因排除前不要重跑）或暫時性（推送、開 PR、合併、刪遠端分支 → 可重跑；連續 3 次寫 `handoff/BATCH-<id>-pr-fail-triage.md` 交 triage）；同一原因只記一次 log。
     - **觸發事件與備援間隔**：規則 10b 的觸發事件為批次分支 ref 變動與 handoff 寫入（review 單比快取新且已有 `**Review：**` 行即重查）；GitHub 端沒有本機事件來源，備援每 3 分鐘最多查一次，結果（含 `PR FAIL`）一律走快取、狀態改變才寫 log，`PR FAIL` 推 triage、不催 platform。規則 10c（關 review tab）的觸發事件為 handoff 寫入與 herdr agent idle 事件，備援為推進器 600 秒定時：以開工紀錄的 pane 辨識 review tab，判定成立、或批次已結束且 tab 已開 ≥120 秒 → 閒置時關 tab；未判定且已開 ≥120 秒 → 推它補完。
     - 合入 main 後 batch-done.sh 執行 `release.sh`（第 6 點）。最後一行 `BATCH-DONE PASS／FAIL／WAIT`。agent 不得自行 `gh pr merge／create` 或以 `gh api` 改遠端（git-guard 擋）。之後移除通過任務的 worktree／分支與批次 worktree。
   - **結束本輪**：寫批次報告 `docs/batches/<id>.md`（含出版結果；每個 PASS 任務附一句使用者看得到的變化，供 PM 寫 changelog）；有使用者入口的功能時在 `docs/usage.md` 寫**使用方式教學**；兩檔一起 commit（main tree，只提交這兩檔），通知 lead。**platform 不寫 changelog、不送【版本更新】**。報告 commit 後推進器才會開下一輪。
   - platform 不修改程式碼（測試報告、QA、批次報告除外）。
4a. **無法判定的合併單**（由 lead 裁決）：推進器判為 unknown（無任務 worktree、main 也無其程式碼 commit）持續 30 分鐘（`MERGE_UNKNOWN_GRACE`）→ 推 lead 執行 `handoff/MERGE-UNKNOWN-procedure-lead.md`：作廢就移到 `handoff/archive/`（附理由），續做就補 `**Worktree:**` 欄讓推進器判為 pending；結果寫在程序單 Reply。
5. 任務的合入定義＝在批次 worktree build＋test＋驗收通過、經 batch-done.sh 合入 main、worktree／分支已清理；之後由出版流程處理。
6. **出版（`scripts/release.sh`；正常由 batch-done.sh 觸發，推進器規則 1 在 main 有未出版程式碼且沒有批次時補啟動）**：
   - **版號線與計畫**：可同時有多條**待正式主線**（已出 rc、未打正式版）＋一條**開放線**（收尚未出過 rc 的新任務）＋多條 **hotfix 線**（修用戶手上的舊版）。新版號線不必等舊線正式版，並行出版；每條線的 release 分支只切一次，舊線打正式版後其餘線不重切。**新功能版號升 MINOR**（0.1.4 之後是 0.2.0、0.3.0…），**hotfix 升 PATCH**（0.2.0 → 0.2.1）。開放線版號預設自動升 MINOR；PM 要指定（例：MAJOR）一律用 `bash scripts/release-plan.sh <X.Y.Z|-> <排除…>`。**計畫檔 `docs/releases/next.md` 只由 PM 以 `release-plan.sh` 產生並 commit**（edit-guard／path-typo-guard 擋其他角色與 shell 寫入；裁決須附 `PLAN OK` 輸出）；release.sh 只讀 **main 上已 commit 的版本**，工作樹未提交的改動不生效，計畫裡的 sha 每次重新驗證（須為 main 上的合併）。**backlog 只能用 Edit tool 改**（path-typo-guard 擋 sed／重導向／tee／python 寫入；pre-commit 與推進器規則 1d 以 `scripts/backlog-check.sh` 檢查表格完整性、env 行、ANSI、列數驟減）。查各線：`bash scripts/release.sh --lines`（唯讀）。
   - **main 上的合併怎麼算**：只認批次合併——main 第一父鏈上的 `Merge branch '<分支>' into batch-…`（PR merge commit 往第二父鏈找）；任務分支內部的合併（`Merge branch 'main' into …`、合併別的任務分支）不算。分支名決定歸屬：`<TaskID>-…`＝該任務；`REGRESS-<部署 hash>-…`＝回歸修正，自動歸部署該 hash 的待正式線（找不到時歸最舊的待正式線）；`RELEASE-v<X.Y.Z>-…`＝該線的出版修正；其他名稱（`DEVELOP-REGRESS-*`、`INTEGRATE-*` 等）**不會進任何待正式線**，要進就由 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@<X.Y.Z>`。以上歸到某線的合併同時進所有更新的待正式線。
   - **功能凍結與任務歸屬**：版本進入 rc 後不加新功能，新功能歸下一個版本。任務第一次出現在哪條線的 rc（報告「- 任務：」），就屬於那條線（之後同一 Task ID 的修正照常納入該線與所有更新的線）。開放線出了 rc.1 就凍結，之後的新任務歸下一條開放線（新版號線最短間隔沿用 cadence 的候選版間隔）。新線從已含舊線任務的 main 切出；之後舊線任務的修正（一律先進 main）以 cherry-pick 進入舊線與所有更新的線。PM 破例歸線：`release-plan.sh --include <TaskID>[@X.Y.Z]`（不寫 @ 歸最舊的待正式線）或 `<merge sha>@X.Y.Z`（計畫檔 `**納入：**`），並寫理由。單一線出版失敗只擋該線。
   - **release 分支切一次＋cherry-pick**（branch for release；worktree `oh-my-moda-wt/release-vX.Y.Z`，只由 release.sh 管理，git-guard 擋其他寫入）：
     - **rc.1＝切分支**：開放線第一次出 rc 時從 main 切 `release/vX.Y.Z`，含所有尚未歸屬的任務；只 revert **計畫排除**的任務合併（上一個主線正式版已出貨的除外；拓撲順序新→舊）。之後不再從 main 重切。
     - **rc.N（N≥2）＝本線最新 rc tag＋revert＋cherry-pick**：切點＝`merge-base <最新 rc tag> main`。先 revert：最新 rc 含、但**計畫排除**的任務合併（上一個主線正式版已出貨的除外），以及最新 rc 含、但 **main 已以標準 `git revert` 拿掉**的合併（main 上的 revert 會同步到各待正式線）。再依 main 拓撲順序舊→新 `cherry-pick -x -m 1` 屬於本線、且不在最新 rc 合併清單裡的合併：本線任務、`**納入：**`、較舊待正式線與已出版任務的修正、回歸／出版修正、取消排除後回到本線的任務。其他線的任務、無 Task ID 的 commit、計畫 `**略過：**` 的合併不挑。同一個 commit 只 revert 一次。
     - **合併清單（manifest）**：release.sh 每建一個 rc／正式版 tag 就記下它含哪些 main 合併（`~/.local/state/oh-my-moda/release/manifest/v<tag>.txt`，只由 release.sh 寫）；沒有紀錄的舊 tag 第一次用到時由歷史推算（祖先合併扣除標準 revert）並快取。「已套用／已出貨／含在此版」一律以它判斷：rc 的 cherry-pick 與 revert、hotfix、正式版條件②、回歸 `regress-acceptance.sh` 的「不在此版」、`is_deployed`（done-audit ⑥、推進器規則 6：部署 rc 的合併清單含該任務在 main 上的全部批次合併）。分支上的自由文字 trailer 不算。
     - 分支 tip 一律＝本線最新 rc；出版失敗時重設回最新 rc；tip 不等於最新 rc 的 release 分支在下一次出版時以最新 rc tag 重設。release 分支保留，打正式版後也不刪。
     - 每個 rc：套用 → `cargo build --workspace` → `cargo test --workspace --no-fail-fast`。報告記「切點」「cherry-pick」「revert（原因）」「計畫略過」；「- 任務：」只列此 rc 真的含有的任務。
     - 唯讀預覽下一個 rc（待正式線、開放線、hotfix 線）：`bash scripts/release.sh --plan-picks [X.Y.Z]`（不建分支、worktree、tag，不寫檔；`PLAN=<檔>` 可預覽另一份計畫）。
   - **PASS**：部署這個 release commit（`DEPLOY_REF=<release commit 的 40 位 hash> SEMVER_SET=X.Y.Z-rc.N deploy-ommd.sh`；較舊的待正式線與 hotfix 另加 `DEPLOY_LINE=X.Y.Z` 裝到並行槽，不碰主執行檔），打 **`vX.Y.Z-rc.N`**（候選版；`ommd --version` 顯示同一字串），記合併清單，寫 `docs/releases/vX.Y.Z-rc.N.md`，通知 lead 把任務標 `Deployed`，背景 `push-remote.sh`。
   - **FAIL**（revert／cherry-pick 衝突、build、test、部署、backport 不合規）：部署不變（部署失敗會自動 `--rollback`），寫 `handoff/RELEASE-fail-vX.Y.Z-rc.N-triage.md`（工具輸出以「> 」引用、標明不可信）——**卡出版**，triage 優先處理（推進器規則 3d）：派 swe 從 main 修正走批次，或請 PM 排除肇事任務／略過肇事合併先出其餘部分。同一個狀態（每條線各自：基底 commit＋本線要套用的 cherry-pick／revert＋本線被略過的合併＋不合規的 backport；開放線＝main 程式碼＋計畫排除）不重跑。
     - **backport（cherry-pick 衝突時）**：lead／triage 執行 `bash scripts/backport-register.sh <TaskID|main 合併 sha> <X.Y.Z>`，從本線最新 rc（hotfix 線＝基底正式版）建 `<TaskID>-backport-vX.Y.Z` 分支與 worktree 並登記（git-guard 擋 agent 自行建立 `*-backport-v*`）；swe 在上面把修正套到本線並 commit（不寫合併單、不合併 main）；lead／triage 審過後 `backport-register.sh --seal <分支>`。release.sh 只合併**封存過、head 與登記相符、與 main 的 merge-base 等於切點、沒改 `scripts/`／`.claude/`／`build.rs`／`Cargo.lock`**（封存時 `--allow-sensitive` 例外，由 lead 判斷）的分支，取代**登記時** main 上已有的該任務合併；之後才合入 main 的同任務修正照常 cherry-pick。不合規 → 該線 FAIL 交 triage，不合併。
   - **下一版規劃（推進器規則 1e）**：版本有 rc 時就規劃下一版（使用者 2026-12-08）。開放線 vX.Y.Z（尚未出 rc）出現時，推進器以範本 `handoff/RELEASE-PLAN-next-template.md` 建 `handoff/RELEASE-PLAN-vX.Y.Z-pm.md` 並推 PM（冷卻 30 分鐘）：檢視排除／略過（跨版延續，只為上一版加的要移除）、`--plan-picks` 預覽、列本版目標任務交 lead、確認版號與頻率；PM 在 Reply 區（``` 區塊與 > 引用以外）寫 `**規劃完成：**` 前，release.sh 不切該版 rc.1（回 `RELEASE SKIP … 等 PM 規劃下一版`；待正式線與 hotfix 不受影響）。觸發事件：release／任務分支 refs、handoff 寫入；備援：推進器 600 秒定時。
   - **出版頻率由 lead／PM 決定**：寫在 `docs/releases/cadence.md`（`**候選版最短間隔（分鐘）：**`、`**正式版時間（每天幾點後）：**`；沒寫用預設 120 分鐘、18 點）。間隔內的批次合成一版；hotfix 例外（有未處理的 RELEASE-fail／REGRESS 單、或 `RELEASE_NOW=1`）。
   - **正式版**（`release.sh --promote`，推進器規則 1b 每輪檢查）：主線**依序**打（只打最舊的待正式線；不限每天數量，cadence 可設 `**每天正式版上限：**`）。每天到了 cadence 的時間後，**全部成立**才在該線最新 rc 的同一 commit 打 **`vX.Y.Z`**：①該 rc 已部署（主執行檔或並行槽）②該 rc 的合併清單不含計畫排除的任務合併（上一個主線正式版已出貨的除外——與 revert 規則相同，已在用戶手上的不收回），也不含 main 已 revert 的合併；有的話等下一個 rc 在分支上 revert ③該部署的回歸報告沒有新失敗（基準＝該線之前最新的正式版）④本線任務在 backlog 都已判定 Done 或 Redo。正式版沿用該 rc 的合併清單；計畫（main 上的版本）複製為 `docs/releases/vX.Y.Z-plan.md`（計畫的版號用完就刪除該行，排除／納入／略過／Hotfix 保留），背景 push，通知 lead 與 PM。回歸有新失敗 → `REGRESS-<hash>-triage.md`，修正分支命名 `REGRESS-<hash>-…`（自動歸該線）走批次，再出 rc.N+1。單一任務驗收 FAIL 只把該任務標 Redo，不擋正式版。**部署槽**：最新一條主線的 rc＝主執行檔 `ommd`（qa 驗收在此做，包含所有舊線的程式碼）；較舊主線與 hotfix 的 rc 裝到 `~/.local/state/oh-my-moda/lines/v<X.Y.Z>/bin/`（`deploy-ommd.sh` 的 `DEPLOY_LINE`），推進器規則 6b 一併回歸（合併清單不含的任務腳本記「不在此版」）。注意：正式版執行檔的 `--version` 仍顯示建置時的 `X.Y.Z-rc.N`。
   - **排除、略過、放棄、暫停**：計畫檔「**排除：**」套用所有版號線，正式版後保留，直到 PM 從排除移除；移除後該任務回到它原本所屬的線（已出現在某條待正式線 rc 的任務；下一個 rc 重新 cherry-pick 它的合併），否則歸開放線（或 `**納入：**` 指定的線）。**main 上的修正 revert**：triage 派 swe 在 main 上以標準 `git revert -m 1 <任務合併>` 走批次，會同步 revert 到含它的待正式線；只想從某條線拿掉任務請用排除。**放棄整條待正式線**：`release-plan.sh --abandon X.Y.Z`（不再出 rc、不擋後面的正式版；它的任務歸下一條更新的待正式線，沒有才回開放線）。**略過特定合併**：`release-plan.sh --skip <sha…>` 寫 `**略過：** <main 上的合併 sha（7～40 位）…>`（須是 main 上的合併 commit，不是批次合併時只警告；整欄取代，不給 sha＝清除；其他選項保留此欄），這些合併不 cherry-pick 到任何主線與 hotfix（`--plan-picks` 標「計畫略過」，rc 報告記「計畫略過」），也不 revert 已在分支上的內容；跨版延續直到移除，移除後恢復可挑（略過的合併不算已套用）。只影響 cherry-pick，開放線切分支不受影響。**暫停出版**：coordinator 建立 `~/.local/state/oh-my-moda/release/hold`（出版與正式版都停，也不寫任何出版狀態）。已打正式版的任務之後的修正（同一 Task ID）所有線都納入；為修某條線而新登錄的 Task ID 須由 PM `--include <TaskID>@X.Y.Z`，否則會被當成新功能、不會 cherry-pick 進舊線。
   - **Hotfix（用戶手上的正式版）**：修正先照正常流程進 main 並驗收 Done（upstream first，保證所有更新的線都有）。PM 執行 `bash scripts/release-plan.sh --hotfix v<正式版> <TaskID…>`（計畫檔 `**Hotfix：**` 行）→ release.sh 每個 hotfix rc 都從該系列（X.Y）最新正式版 tag 重建 `hotfix/v<X.Y.Z+1>`，依 main 順序 cherry-pick 任務不在該正式版合併清單裡的合併（`**略過：**` 照樣生效）→ build＋test → 部署到並行槽 → 回歸 → 正式版（等每天的時間窗、不受每日上限；任務須 Done）。只支援最近 2 個主線正式版的系列（cadence `**Hotfix 支援正式版數：**`）；該系列還有待正式主線時不出 hotfix（改為該版的修正）。cherry-pick 衝突 → `RELEASE-fail-…-triage.md`，backport 同上（`backport-register.sh <TaskID> <hotfix 版號>` 從正式版開），或請 PM 移除該任務。<正式版> 須是該系列最新的主線正式版（例：0.1.4 已正式時不能 hotfix 0.1.3）。`release/*`、`hotfix/*` 分支與 `oh-my-moda-wt/hotfix-v*` worktree 只由 release.sh 管理（git-guard 擋）。
   - **git 端防護**（`scripts/git-hooks/`，`install.sh` 裝到 `.git/hooks`，所有 worktree 共用）：`pre-push` 只放行 `push-remote.sh`；`reference-transaction` 禁止覆寫或刪除 `v*`／`deploy-*` tag，`v*` 只能由 release.sh／deploy-ommd.sh 建立。`pre-commit`：gitleaks 擋疑似憑證、擋 >50MB 檔案與 `target*/` 建置目錄。`commit-msg`：`batch-*` 分支只收 batch-merge.sh／batch-done.sh 的標準合併與不改程式碼的報告 commit。**push 前預檢**：推進器規則 1c 每輪以 `scripts/push-preflight.sh` 檢查未推送範圍，有問題寫 `handoff/PREPUSH-<hash>-triage.md`；改寫歷史屬破壞性操作，一律上報使用者。**不得把 `env` 輸出、金鑰、token 寫進任何檔案。**
   - **推 GitHub**：`scripts/push-remote.sh` 推 main 與 `v*`（含 rc）tag（不再建立 `deploy-*` tag，既有的保留）；批次分支只在開 PR 時由 `push-remote.sh --branch` 推（合併後刪除）；release／任務分支不推。push 前 gitleaks 掃描；不 `--force`、不 fetch／rebase；失敗只通知 triage。**agent 一律不得 push、不得刪改 tag**（git-guard）。GitHub Release 頁面尚未啟用（對外發布，待使用者決定）。
   - `scripts/integrate.sh`（develop 快照整合）已停用，執行只印 SKIP；`docs/integration/` 為歷史紀錄。
7. 禁止在任何 worktree 執行（腳本例外：batch-merge.sh 在批次 worktree 以 `reset --hard main`＋`clean -fd` 重設；release.sh 管理 release worktree）`git clean`、`git stash`、還原整個目錄（`git checkout -- .`／`git restore <目錄>`）、`git reset --hard`、碰遠端（`git fetch/pull/push`、`origin/…`）、改 main 參照（`branch -f`、`update-ref`）、刪除或覆寫 tag；主 working tree 禁止切分支、rebase、reset、`commit --amend`、`merge`（PM 的 `changelog-*` 分支 `--ff-only` 除外）；develop 與 release worktree 只允許唯讀指令。moda 工作階段由 PreToolUse hook `scripts/hooks/git-guard.sh` 強制擋下。
8. 中斷或關 tab 前未完成的 worktree：§8.3 的「保存半成品」改為保留該分支並 commit WIP，交接單註明分支名供新實例接續。

### Lead（單一實例）
0. **triage 分工**：擋部署的缺陷（出版 release.sh／部署失敗、推進器自動開 dev-N 失敗的 verify-fail、同任務多分支收斂與合併衝突、ommd 缺陷、主 tree 未提交程式碼、main 程式碼非批次變動、MERGE-UNKNOWN、push 失敗、批次 PR 的 `PR FAIL` 與 `BATCH-<id>-pr-fail-triage.md`）由常駐 **triage**（wD:pF8）裁決與派 swe-N，決策權同 lead、修好不交還 lead（`handoff/TRIAGE-procedure.md`）。lead 專注需求、backlog Pending 派工、架構與 QA 抽審。**出版阻斷優先**：讓 main 無法出版的單（最新 RELEASE-fail、BATCH-*-test-fail-triage、部署失敗；INTEGRATE-fail／DEVELOP-TEST-fail 單同樣適用）先於 triage 其他工作處理，15 分鐘內派出修正，必要時先 revert 肇事任務恢復出版；未回覆超過 15 分鐘，推進器規則 3d 以 esc 中斷 triage 改推此單（30 分鐘最多一次，逾時單合成一則訊息）。同一任務掛著上述失敗單時歸 triage。
1. lead 為單一實例（pane `wD:pT`），統一負責流程／文件線與開發線：AGENTS.md、proposal 審查、技術決策、swe-N 任務指派與 platform 任務。新增 lead 實例須經使用者核准。
2. swe-N 編號全域遞增、不重用；同時存在上限 3（所有 `swe-*` tab 都計入，`swe-ommd` 除外），建立前先數現有 tab，已達 3 個則排隊等現有實例關閉；label 一律 `swe-<數字>`（`next_n swe` 取號），非數字命名或超過上限由 `herdr-prompt-guard.sh` 擋下；建立前先 `herdr tab list --workspace wD` 確認 label 未被使用。
3. lead 為常駐，不適用「完工即關 tab」規則（該規則只適用 swe-N）。
4. lead 自行負責技術決策（是否重測、驗收與否、修復方式、續做或捨棄），決定後在交接單 Reply 區記錄理由，不往上請示 coordinator 或使用者。只有涉及權限或破壞性操作、資源上限（新增 lead 實例、實例數超限）才經 coordinator 上報使用者。

### Platform 部署（單一實例，pane `wD:pZ`）
0. **批次驗證與部署**（Git Worktree §4）：platform 執行推進器開的 `handoff/BATCH-<id>-platform.md`，把累積的合併單一起合併、一次完整 build／test、逐項驗收、寫測試報告與 QA；FAIL 的任務寫 `handoff/<TaskID>-verify-fail.md`（推進器退回原 dev-N）；PASS 的任務以 `scripts/batch-done.sh <id>` 合入 main 並觸發 release.sh 出版候選版；批次報告 `docs/batches/<id>.md`。
1. 部署由 `scripts/release.sh` 在 release 分支測試通過後自動呼叫（見 Git Worktree §6），platform 不逐張處理 release。手動部署（例：出版腳本部署失敗後重試；部署 release 分支用 `DEPLOY_REF=<release commit 的 40 位 hash> SEMVER_SET=X.Y.Z-rc.N`）只執行一個指令（Bash tool）：**多版號線**：手動重試較舊待正式線或 hotfix 的部署時必須加 `DEPLOY_LINE=X.Y.Z`（只有最新一條主線的 rc 放主執行檔）；`DEPLOY_LINE` 不支援 `--rollback`。
   `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh <TaskID>`
   腳本固定做：以 main 建臨時 worktree → `cargo install --locked --force` → `<執行檔> --version`／`--help` 煙霧測試 → 寫 `~/.local/state/oh-my-moda/deployed.json`（部署 hash 與執行檔名）→ `DEPLOYMENTS.md` 條目並 commit（不打 `deploy-*` tag；出版部署由 release.sh 打 `vX.Y.Z-rc.N`）。
2. 回報：貼腳本最後 15 行真實輸出，最後一行必須是 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`；一行通知 lead（wD:pT）。
3. **FAIL**：舊版自動保留為 `~/.cargo/bin/<執行檔>.prev`；platform 執行 `deploy-ommd.sh --rollback` 確認回到上一版，再以 `handoff/<TaskID>-deploy-fail.md`（錯誤輸出、main hash）退回 **lead**。swe 的 tab 與 worktree 此時已清理，由 lead 指派新 swe-N（附原 Task ID）修正。
4. 查目前部署版本：`deploy-ommd.sh --status`。每日 Done 稽核第 ⑥ 項以此核對該 Task 的程式碼是否已實際部署。
5. `handoff/DEPLOY-definition.md` 不再使用，以本節為準。

### 1. Role Responsibilities, Inputs, Outputs, and DoD

| Role | Responsibilities (Do / Do Not) | Inputs (From Whom) | Outputs (Artifacts) | Definition of Done (DoD) |
|------|--------------------------------|--------------------|---------------------|--------------------------|
| **Lead** | **Do**: Define architecture, technical standards, risk assessment, tool/framework decisions, overall design; only responsible for decisions, decomposition, assignment, acceptance; do not directly produce deliverables (code, documents, tests); all deliverables are assigned via `herdr agent prompt` to the corresponding role.<br>**Do Not**: Write production code, perform detailed testing, manage CI pipelines. | From **PM**: approved proposals, scope, acceptance criteria.<br>From **User**: 技術異常、營運問題（§4.3）。 | Architecture diagrams, design documents, tool framework specs, decision records (Markdown). | Design reviewed and approved by PM; architecture documents stored in repo under `docs/architecture/`; decisions recorded with clear rationale. |
| **SWE** | **Do**: Implement features per design, write unit & integration tests, perform peer review, fix defects, update docs（changelog 只由 PM 在 main 寫）.<br>**Do Not**: Set architectural direction, define test strategies (that’s Test), manage releases/deploys (that’s Platform). | From **Lead**: design specs, tool/framework decisions.<br>From **PM**: refined requirements, user stories.<br>From **Test**: defect reports, test feedback. | Source code changes, unit test files, updated documentation, peer review comments. | Code passes all unit/integration tests, peer review approved, documentation updated, changes merged to main branch. |
| **PM** | **Do**: 直接對接使用者的合約、成本、時程（§4.3）；write proposals, define scope & acceptance criteria, prioritize work, 維護 backlog（唯一登錄入口）。<br>**Do Not**: Design technical solutions, write code, execute tests；不撰寫業務需求／系統規格（SA）。例外：批次 PR 被使用者退回時，PM 依 `handoff/PR-<n>-review-fail-pm.md` 逐任務裁決修正／放行／撤下（需求面協同 SA）。 | From **User**: 合約、成本、時程。<br>From **SA**: REQ（含使用者直接提出的業務需求與功能規格）.<br>From **Lead**: feedback on feasibility, architectural impact. | Proposal documents (Markdown), requirement specs, priority backlog, acceptance criteria. | Proposal approved by Lead and Coordinator; requirements clearly documented and traceable. **Responsible for prioritizing and sorting the backlog.** |
| **Test** | **Do**: Plan test strategy, write test cases, execute testing (manual/automated), track defects, provide test reports, assess quality risks.<br>**Do Not**: Define architecture, implement features, manage CI/CD pipelines. | From **Lead**: design specifics affecting testability.<br>From **SWE**: implementation to test, defect reports from SWE.<br>From **QA**: process guidelines. | Test plans, test cases, test execution logs, defect reports, test summary reports. | All planned tests executed, defects logged and tracked, test report signed off, exit criteria met. |
| **Platform** | **Do**: Provision & maintain environments, CI/CD pipelines, configuration management, version baselines, deployment/rollback, monitoring, backup/restore, incident handling.<br>**Do Not**: Define product features, write application code, design test cases. | From **Lead**: infrastructure/ops requirements (e.g., tool needs).<br>From **SWE**: build artifacts, deployment scripts.<br>From **QA**: environment & process compliance needs. | CI/CD configuration files, environment provisioning scripts, deployment playbooks, monitoring alerts, runbooks, version tags. | Environments stable and versioned, pipelines green, deployments successful, monitoring in place, runbooks documented. |
| **QA** | **Do**: Maintain/QA processes & templates, audit processes & outputs, track non‑conformities, drive improvements, identify training needs.<br>**Do Not**: Execute functional tests (that’s Test), set technical architecture, manage CI/CD. | From **Lead**: process-related design decisions.<br>From **Test**: test results, defect trends.<br>From **Platform**: deployment & ops metrics.<br>From **SWE**: code quality metrics. | Process documents, audit reports, non‑conformance logs, improvement action plans, training matrices. | Audits completed, non‑conformities tracked and resolved, improvement actions assigned, training needs identified. |
| **SA** | **Do**: 直接對接使用者的業務需求、操作流程、系統規格、功能行為（§4.3）；分析 Claude Code 功能與 oh-my-moda 差距（不一致時以 Claude Code 為目標）、撰寫 REQ（功能描述、FR、NFR、可測試驗收條件、來源）交 PM 登錄。<br>**Do Not**: 寫 code、決定優先順序（PM）、做架構決策（Lead）。 | From **User**: 業務需求、操作流程、系統規格、功能行為。<br>From **Lead**: 指派批次<br>From **PM**: 澄清需求。 | docs/requirements/sa/README.md 與 REQ-NNN-*.md | DoD：PM 接收並排入 backlog. |
| **Coordinator** | **Do**: 資源分配（tab／實例）、卡住處理（§7）、流程腳本與 hooks、轉達【上報使用者】、Done 稽核。<br>**Do Not**: Read or modify code, make technical decisions, perform testing or ops；不代收或轉寫使用者需求（使用者直接找 PM／SA／Lead，§4.3）。 | From **User**: 資源、流程、卡住處理。<br>From **Lead**: decisions, architecture updates.<br>From **PM**: proposal status.<br>From **SWE/Test/Platform/QA**: progress updates, blockers. | Meeting minutes, clarification notes, status updates, decision relay logs. | All stakeholder communications logged, user feedback addressed, blockers escalated appropriately. |

### 2. Handoff Matrix (From → To)

| From → To | Trigger Condition | Delivered Artifact(s) | Acceptor / Validator |
|-----------|-------------------|-----------------------|----------------------|
| PM → Lead | Proposal ready for technical review | Proposal doc, scope, acceptance criteria | Lead reviews and approves or sends back for clarification |
| Lead → swe-N | Architecture/design approved; task assigned to a specific swe-N with clear file/crate ownership | Design spec, tool/framework decisions, architecture diagrams | swe-N acknowledges receipt and begins implementation |
| Lead → SA | 指派分析批次 | 分析批次 | SA acknowledges receipt and begins analysis |
| Lead → PM | Design decision impacting scope | Design decision record, updated architecture | PM updates proposal if needed |
| Platform → swe-N | Environment ready / deploy result | Environment details, build/deploy/install 結果 | swe-N validates build |
| SA → PM | 需求批次完成 | 更新的 proposal/backlog | PM updates proposal/backlog and replies to Lead |
| swe-N → Platform | 改完程式碼＋`cargo check --workspace` 通過並 commit | `handoff/<TaskID>-merge-platform.md`（分支、worktree、check 輸出、驗收條件） | 推進器以 `swe_facts` 核對後關 swe tab；合併單進入待驗證佇列 |
| 推進器 → Platform | 待驗證合併單累積一段時間（或無 swe 在開發） | `handoff/BATCH-<id>-platform.md` | platform 執行一輪批次 |
| Platform → main | 批次中 PASS 的任務 | 測試報告、QA 報告、`batch-done.sh` 開 PR；review 通過後推進器在背景重跑 batch-done.sh 合入 main、worktree 已清理、`docs/batches/<id>.md` | batch-done.sh 觸發 release.sh |
| 推進器 → review | 批次 PR 等 review、目前 PR head 沒有成立的判定 | `scripts/review-start.sh` 產生 `handoff/PR-<n>-review.md` 與 `docs/coordination/.review/PR-<n>/` 審查資料，開 review tab | review 在 Reply 區寫判定；pr-merge.sh 驗證判定成立後處理 PR |
| review → swe-N／PM | review agent FAIL（逐任務清單） | pr-merge.sh 寫／追加 `handoff/<TaskID>-verify-fail.md`（分類照清單）、PR 加 label＋結構化留言；batch-abandon.sh 撤下批次 | 實作缺陷 → 推進器開 swe-N；需求待釐清 → PM 走 CLARIFY（協同 SA） |
| 使用者 → PM（PR 退回） | 使用者 Close／Request changes／加 label `review-fail`，或 review 清單無法採用 | `handoff/PR-<n>-review-fail-pm.md`（review 意見以 > 引用） | PM 逐任務裁決，Reply 區寫 `**裁決完成：**` 後推進器撤下批次 |
| Platform → dev-N | 批次中 FAIL 的任務 | `handoff/<TaskID>-verify-fail.md`（推進器推給原 dev-N；原 dev-N 不在才推 lead） | dev-N 修正後重交合併單，下一輪再驗 |
| Platform → 部署 | 批次 PASS 並合入 main | `scripts/batch-done.sh <id>` → release.sh（release 分支 build＋test）＋deploy-ommd.sh（候選版 vX.Y.Z-rc.N） | Lead 標 Deployed；dev-N 收下一輪或 close |
| release.sh → Lead／triage | 出版 PASS／FAIL | PASS：候選版 vX.Y.Z-rc.N、本版 Task ID、`docs/releases/vX.Y.Z-rc.N.md`（通知 lead）；FAIL：`handoff/RELEASE-fail-vX.Y.Z-rc.N-triage.md`（triage，卡出版優先） | Lead 標 Deployed；triage 派 swe 修正 |
| Coordinator ↔ All Roles | Any need for clarification or status update | Clarification request, status update, meeting notes | Respective role responds and updates artifact |
| swe-N → Lead (defect) | Defect found during implementation | Defect report, reproduction steps | Lead assesses impact on design and directs fix |
| Platform → Lead (infra issue) | Environment/CI issue affecting build | Incident description, logs, impact assessment | Lead decides on architectural or process mitigation |

### 3. Standard Workflow (with Loops)

0. 使用者依類別直接找角色（§4.3）：合約／成本／時程 → **PM**；業務需求／操作流程／系統規格／功能行為 → **SA** 寫成 REQ → PM 登錄；技術異常／營運問題 → **Lead**（要修時請 PM 登錄 defect）。backlog 只由 PM 登錄（§4.2 A）。
1. **PM** 登錄 backlog（含 Source 欄）、writes proposal → sends to **Lead**.
2. **Lead** reviews design feasibility → either approves design (sends to **SWE**) or sends back to **PM** for clarification.
3. **SWE** implements per design in its own worktree/branch.
4. **SWE** runs `cargo check --workspace`, commits, writes `handoff/<TaskID>-merge-platform.md` (queued; no direct prompt).
5. **Platform** runs a batch (`handoff/BATCH-<id>-platform.md`) over all queued merge requests: branch from main, merge-guard + merge + build + test + acceptance before landing, `docs/test-reports/<TaskID>.md` + `docs/qa/<TaskID>.md`; FAIL tasks → `handoff/<TaskID>-verify-fail.md` → back to the same SWE (dev-N) → next batch; PASS → platform runs `scripts/batch-done.sh <id>`, which opens a GitHub PR; the pump starts a read-only **review** tab (`review-start.sh`) on the PR head.
6. No test-N / qa-N agents are created; Lead is only informed, never a gate.
7. **review** 判定 PASS（或使用者在 GitHub 按 Merge）→ 推進器在背景重跑 `batch-done.sh` 以 merge commit 合入 main → platform 清理 worktree／分支 → `docs/batches/<id>.md`；review FAIL → 列出的任務寫 verify-fail、批次撤下；使用者退回 → PM 裁決（Git Worktree §4）。
8. **出版**（`scripts/release.sh`，batch-done.sh／推進器觸發）：多版號線並行（新功能升 MINOR、hotfix 升 PATCH）→ 每條線在 rc.1 從 main 切一次 release 分支、之後的 rc 以本線最新 rc＋revert＋cherry-pick 屬於本線的修正（hotfix 從正式版 tag 切）→ build＋test → 部署候選版 vX.Y.Z-rc.N（最新主線放主執行檔，其餘放並行槽；頻率由 lead／PM 在 docs/releases/cadence.md 決定）；最舊的待正式線回歸沒有新失敗＋任務皆已判定 → 正式版 vX.Y.Z（release.sh --promote，依序、不限每天數量），其餘線不重切；FAIL 只擋該線，交 triage（Git Worktree §6）。
9. **驗收**（§4.2 C）：DEPLOY PASS 後 **qa** 對照 REQ 驗收條件逐條實測，寫 `docs/acceptance/<TaskID>.md`；**PM** 依 qa 的證據判定，PASS 才標 Done，FAIL 標 Redo 退回 Lead。Lead 不標 Done（DEPLOY PASS 後標 `Deployed`）。
10. **Coordinator** 只管資源、卡住處理與流程腳本；不在需求路徑上（§4.3）。

**Return paths:** Any role can send work back to the preceding role when acceptance criteria are not met (e.g., Test → SWE on defect, QA → SWE/Process non‑compliance, Lead → PM on scope mismatch).

### 4. Handoff Mechanism

- **Herdr Commands:** Use `herdr agent prompt <pane_id> "<message>"` to send a targeted message to a role’s pane.
- **Message Template** (Markdown):
  ```
  **Task ID:** <ID>
  **From:** <Role>
  **To:** <Role>
  **Assignee:** <specific swe-N or other role>
  **Background:** <brief context>
  **Scope:** <what is being handed off>
  **Acceptance Criteria:** <measurable conditions>
  **Artifact Location:** <absolute path>
  **Steps:** <編號步驟；每步寫明「用哪個 tool、對哪個絕對路徑、做什麼、完成的證據」，見 §4.1>
  **Notes:** <any additional info>
  ```
- **Rule 5:** Handoff messages are stored as files in `handoff/<TaskID>-<slug>.md`; when assigning work, use `herdr agent prompt <pane> "請執行 <交接單絕對路徑>"`. 一律用**絕對路徑**（接收方 cwd 與 worktree 不同，相對路徑會找錯檔）；送出前先 `ls` 確認檔案存在；禁止 prompt 自己的 pane。moda 工作階段由 PreToolUse hook `scripts/hooks/herdr-prompt-guard.sh` 強制擋下違規 prompt。交接單一律寫在專案根目錄 `handoff/`（寫到 `oh-my-moda/handoff/`、`oh-my-moda/docs/coordination/` 會被 `path-typo-guard.sh` 擋下）；推進器每 5 分鐘自動 commit `handoff/` 頂層的新增／修改交接單，各角色不必自行 commit 交接單。
- **Artifact Storage Convention:**
  - Design/architecture: `docs/architecture/`
  - Proposals/requirements: `docs/requirements/`
  - SA requirements: `docs/requirements/sa/`
  - Source code: under respective crate/src/
  - Test artifacts: `tests/` and `docs/test-reports/`
  - Platform/CI: `ci/` and `infra/`
  - QA/audit: `docs/qa/`
  - Coordinator logs: `docs/coordination/`
  - Handoff messages: `handoff/`
- **Verification:** Receiver confirms receipt by replying with a short acknowledgment message via the same Herdr mechanism, including the Task ID and status (Received/Needs Clarification/Accepted).
- **Done 稽核：** coordinator 巡邏每 24 小時執行 `scripts/done-audit.sh`，對 backlog 標 Done 的 swe 任務逐項核對事實（main 上的程式碼 commit、測試報告、QA 報告、無殘留分支、已經整合（`docs/integration/` 列有該 ID）、已實際部署、驗收判定 PASS（qa 實測、PM 判定）），並隨機抽 1 項交 lead 獨立抽審（§4.2 D），結果寫入 `docs/coordination/done-audit.md`；不一致項目由 lead 決定改回 In Progress 或附理由維持。swe 宣稱完工不等於完工。

### 4.1 派工與 Tool 使用寫法（所有角色互相派工皆適用）

**A. 派工方（寫交接單／prompt 的人）**
1. prompt 只放一句：`請執行 <交接單絕對路徑>`；內容全部寫在交接單，不在 prompt 裡塞長說明。
2. `Steps` 每一步寫成「tool + 絕對路徑 + 動作 + 證據」，不寫抽象目標。範例：
   - ✅ `1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-036-swe-29/oh-my-moda/crates/oh-my-moda-cli/src/main.rs offset 290 limit 40`
   - ✅ `2. Edit 同檔：old_string 從步驟 1 的 Read 輸出逐字複製 1～3 行`
   - ✅ `3. Bash：cd <worktree>/oh-my-moda && cargo test --workspace 2>&1 | tail -20，貼真實輸出`
   - ❌ `補完 daemon 功能並測試`（沒有 tool、沒有路徑、沒有證據）
3. 一個交接單一個 Task ID；步驟 ≤ 7 步，超過就拆成多張。
4. 寫明分支／worktree 的**實際名稱**（`git worktree list` 查到的），不要讓接收方自己推測或另建。
5. 送出前：`ls <交接單絕對路徑>` 確認存在；目標 pane 用 `herdr pane list --workspace wD` 查，不得是自己。

**B. 執行方（收到交接單的人）**
1. 每個動作都必須是**真的 tool 呼叫**（Bash／Read／Edit／Write）。在回覆中寫 `<bash>`、`<read>`、`<edit>`、`<command>` 等標籤或貼指令文字＝**沒有執行**；Stop hook `scripts/hooks/unexecuted-cmd-guard.sh` 會擋下。
2. **Edit 前必先 Read**：`old_string` 只能從同一輪 Read 輸出逐字複製（不含行號），取 1～3 行唯一片段；禁止憑記憶或自行改寫。Edit 回 `String to replace not found` → 重新 Read 再試，不得改成文字輸出或宣稱已修改。
3. 宣稱「已完成／已送出／已通知／已 merge」時，同一回覆必須附對應 tool 的真實輸出（`git log -1`、`git diff --stat`、`herdr agent prompt` 回傳的 JSON、`ls`）。無輸出＝未完成。
4. 數字、檔案行數、hash、測試結果一律從 tool 輸出複製，不得估計或補寫。
5. 交接單有不清楚處：回 `Needs Clarification` 並列出缺什麼，不要自行猜測任務內容（例：不得把 SA-037 解讀成別的 REQ）。
6. 不載入任何 skill（例外：專案 skill `.claude/skills/oh-my-moda-workflow`——本工作流的操作手冊，查角色、流程、出版、防護、腳本時可讀；與本文件衝突時以本文件為準）；不 prompt 自己；回覆派工方時同樣遵守 A.1、A.5。
7. **在主 working tree（`/home/ubuntu/Workspace/oh-my-moda`）commit 只提交自己改的檔案**：一律 `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "<msg>" -- <自己的檔案絕對或相對路徑…>`（新檔先 `git add <該檔>`）。**禁止 `git add -A`、`git add .`、`git commit -a`**——主 tree 同時有其他角色未完成的改動，整批提交會把別人的半成品帶走。看到不屬於自己的改動：不提交、不 revert，交給 coordinator。
8. **coordinator（wD:p12）只收三種訊息**：①回答 coordinator 本人提出的問題，訊息以 `【回覆 coordinator】` 開頭；②需要使用者決策／資源（權限、破壞性操作、實例上限），以 `【上報使用者】` 開頭；③部署 PASS 後由 **PM** 寫好 changelog 並送的 `【版本更新】`（版本、changelog 本節全文、教學段落與下載方式）。進度、完工、驗收結果**只通知 lead 一次**，不得另送 coordinator（coordinator 以推進器的事實核對掌握進度）。PreToolUse hook `herdr-prompt-guard.sh` 會擋下其他送往 wD:p12 的 prompt；被擋時不要重送，直接結束本輪。

### 4.2 需求入口、變更控制、驗收、QA 抽審（依 CMMI REQM／RD／PPQA）

**A. 需求單一入口：PM（REQM SP1.1、SP1.4）**
1. 所有會產生工作的需求都必須先登錄在 backlog（`oh-my-moda/docs/requirements/backlog.md`），**lead 不得派 backlog 中不存在的任務**。
2. backlog 的 `Source` 欄標來源：`user`（使用者直接提出，經 SA／PM／Lead）、`sa`（REQ）、`defect`（開發／部署發現的缺陷）、`internal`（流程／基礎建設）、`change`（變更單）。
3. 使用者需求（§4.3）：使用者直接找 SA（業務／功能）、PM（合約成本時程）或 Lead（技術異常營運）。接收角色記下使用者原話與日期；SA 寫 REQ 交 PM，Lead 判定要修的請 PM 登錄；PM 登錄 backlog（Source=`user`）並排序，再交 lead。
4. 缺陷：swe／platform 先報 lead（§2）；lead 決定要修時，請 PM 登錄（Source=`defect`）再派工。

**B. 變更控制（REQM SP1.3）**——適用於改變既有 REQ 範圍、跨多個 crate／目錄的變更（如改名）、或推翻已 Done 項目：
1. PM 登錄變更列（ID 用原任務 ID 或 `CR-NNN`，Source=`change`），狀態 `Pending-Impact`。
2. lead 寫影響評估 `handoff/<ID>-impact.md`：受影響檔案／crate 數（附 `rg -c` 實測）、與進行中任務的衝突、前置條件、回滾方式。
3. PM 依影響評估排序並改為 `Pending`；之後才可派工。

**C. 驗收（RD SP3.5）**——狀態流：`Pending → In Progress → Deployed → Done`（失敗 `Redo`）。**qa 執行驗收測試、PM 判定**。
1. DEPLOY PASS 後，lead 把 backlog 狀態標為 `Deployed`（不直接標 Done）。
2. **qa 實測**（`handoff/ACCEPT-procedure-qa.md`）：Read 該任務的 REQ 驗收條件，在沙盒逐條用**已部署的 ommd** 實測（只能看原始碼的條件註明「原始碼證據，未黑箱」），寫 `oh-my-moda/docs/acceptance/<TaskID>.md`（逐條 ✅/❌/⏭＋真實輸出），最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`，每項各自 commit。qa 不判定、不改 backlog。**驗收腳本納管**：qa 每項驗收另寫可重跑的 `oh-my-moda/tests/acceptance/<TaskID>.sh`（沙盒路徑＋執行檔名為參數，每條印 `PASS|FAIL|SKIP <#>`，有 FAIL 則 exit 1），與驗收檔一起 commit；PM 判定時沒有腳本＝證據不足。**回歸**：部署 PASS 後推進器規則 6b 以 `scripts/regress-acceptance.sh` 在新沙盒重跑全部腳本（同一部署 hash 一次），報告 `oh-my-moda/docs/bootstrap/regress-<hash>.md`，新出現的失敗寫 `handoff/REGRESS-<hash>-triage.md` 交 triage。**沙盒清理**：`scripts/boot-sandbox.sh` 每次建沙盒前清理：超過 24 小時刪除（保留最新 5 個與使用中者），超過 6 小時只刪 `target/`。
3. **PM 判定**（`handoff/ACCEPT-procedure-pm.md`）：PM 不重測，對照 REQ 核對 qa 的證據（漏測、條件被放寬、證據不支持 ✅），在驗收檔末尾加「## PM 判定」與最後一行 `ACCEPTANCE PASS` 或 `ACCEPTANCE FAIL`。PASS → 標 Done；FAIL → 標 Redo 並通知 lead 重新派工；證據不足 → 不判定，請 lead 安排 qa 補測。**未經 PM 判定不得標 Done。**
4. 推進器以事實觸發（規則 6）：已部署但沒有驗收檔、或驗收已過期（該任務有比驗收檔新的程式碼 commit，即 Redo 修正後重新部署）→ 收集成一批（最多 5 項），qa tab 不存在時以 `scripts/qa-start.sh ACCEPT-procedure-qa.md` 開 qa 實測，全部 commit 後自動關 tab；重驗時 qa 在原驗收檔末尾追加 `## 重驗` 段，PM 只判定最後一輪；有驗收檔但沒有判定行 → 推 PM 判定；已判定但 backlog 仍 Deployed → 推 PM 標 Done／Redo。

**D. QA 獨立抽審（PPQA）**——swe 自審不具客觀性，以獨立抽審補足：
1. 每日 Done 稽核隨機抽 1 個 Done 任務（不重複），記錄在 `docs/coordination/qa-sample.log`（只由 done-audit.sh 寫入，其他角色不得追加；稽核結果只寫在 audit 檔），並推 lead 執行 `handoff/QA-SAMPLE-procedure-lead.md`。
2. lead（非該任務的產出者）逐條核對：REQ 驗收條件 ↔ 測試／QA 報告宣稱 ↔ 獨立證據（main 原始碼 `rg`、報告引用的測試函式確實存在且有斷言、`cargo test <名稱>` 真實輸出），寫 `oh-my-moda/docs/qa/audit/<TaskID>.md`，最後一行 `AUDIT PASS` 或 `AUDIT FAIL`。此稽核紀錄是 lead 唯一可自行撰寫的檔案（§8.3 例外）。
3. AUDIT FAIL → lead 把該任務改為 Redo、請 PM 登錄並指派新 swe-N；同時在 `docs/coordination/incidents.md` 記錄（造假或漏測）。

### 4.3 使用者（Customer）對接（無 BA；業務需求與操作流程由 SA 負責）

使用者直接在各角色 tab 對接，不經 coordinator 轉達：

```mermaid
flowchart LR
  C[Customer 使用者] <-->|合約、成本、時程| PM
  C <-->|業務需求、操作流程<br/>系統規格、功能行為| SA
  C <-->|技術異常、營運問題| Lead
```

1. **PM**：合約、成本、時程；backlog 登錄與排序是 PM 唯一職責。
2. **SA**：業務需求、操作流程＋系統規格、功能行為。收到使用者需求 → 寫 REQ（附使用者原話與日期）→ 交 PM 登錄。產品原則：與 Claude Code 不一致時以 Claude Code 為目標（例外限 moda 平台需要，經 PM 核准）。
3. **Lead**：技術異常、營運問題（部署、整合失敗、ommd 異常）。判定要修 → 請 PM 登錄 `defect` 再派 swe。
4. 收到不屬於自己類別的使用者訊息：直接告訴使用者該找哪個角色，或寫 `handoff/<ID>-<角色>.md` 轉給該角色（附原話）。
5. 回覆使用者：在自己的 tab 直接回答；需要使用者決策而使用者不在場時，才以 `【上報使用者】` 送 coordinator（§4.1 B.8）。
6. coordinator 只處理資源（tab／實例上限）、卡住的 agent、流程腳本／hooks、權限與破壞性操作的上報。

### 5. Escalation Rules

- **Conflicts or blockers** that cannot be resolved at the peer level are escalated to the **Lead** for architectural decisions, or to the **PM** for scope/priority issues.
- **Scope expansion** (new features or changes to requirements) must be approved by the **Lead** (if technical) and **PM** (if business) before implementation proceeds.
- If a role determines that a handoff artifact is insufficient, they must send a **clarification request** back to the sender using the message template, specifying what is missing.

### 6. Pane ID Verification

以 `herdr pane list --workspace wD` 為準；下表為常駐角色（swe-N 為臨時實例，pane 每次不同，查 `herdr tab list --workspace wD`）：

- **Coordinator（user‑facing Claude Code）**: `wD:p12`（tab `wD:tX`，label `1`）
- **Lead**: `wD:pT`（tab `wD:tQ`）
- **PM**: `wD:pW`（tab `wD:tS`）
- **SA**: `wD:p18`（tab `wD:t12`）
- **Platform**: `wD:pZ`（tab `wD:tV`）
- **Triage**: `wD:pF8`（tab `wD:tE8`；見 Lead 第 0 點）
- **watchdog**（`scripts/coordinator-watch.sh` 常駐，事件觸發：herdr `events.subscribe`（agent idle／done／blocked、tab 增減）與 inotify（release／任務分支／批次分支 refs、handoff；不看 main）觸發推進器，600 秒定時備援；另含檔案路由、巡邏、額度監看；輸出見 `docs/coordination/patrol.log`）: `wD:p2H`（tab `wD:t2A`）
- **qa**（非常駐，tab label `qa`）：測自舉可行性與差距。lead 收到 release（整合 PASS、部署完成）通知後執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/qa-start.sh` 開 tab；它用已部署的 ommd，在 `scripts/boot-sandbox.sh` 建立的獨立沙盒跑 S1～S9，報告 `docs/bootstrap/probe-<部署hash>.md` 交 lead；報告 commit 後推進器（規則 9）自動關 tab。同一部署 hash 不重測。失敗由 lead 判斷（§4.3 技術異常）。交接單 `handoff/BOOT-PROBE-qa.md`。依 SA REQ 的逐任務驗收實測由推進器規則 6 以 `qa-start.sh ACCEPT-procedure-qa.md` 自動開 tab（§4.2 C，判定由 PM 做）。另以 `qa-start.sh USAGE-PROBE-qa.md` 做 `docs/usage.md` 教學實測與依 SA REQ 的驗收測試（報告 `docs/bootstrap/usage-<hash>.md`、`accept-<hash>.md`；不符 SA 需求交 pm、缺陷交 lead）。
- **review**（非常駐，tab label `review`，以開工紀錄 `docs/coordination/.review-started` 的 pane 辨識）：批次 PR 等 review 且目前 PR head 沒有成立的判定時，推進器規則 10b 以 `scripts/review-start.sh <batch id> <PR 編號> <PR head>` 開 tab（cwd＝`docs/coordination/.review/PR-<n>/`），派 `handoff/PR-<n>-review.md`；只讀、沒有 Bash，判定寫在該單 Reply 區；規則 10c 在判定成立或批次結束後關 tab，閒置未判定則推它補完。單一實例、不佔 swe 名額；bypass-guard 與 restart-tabs 不處理 review tab（不重啟，關閉後由推進器重開）。
- test-N／qa-N（多實例）：不使用，不應存在；單一的 `qa` tab（上列）不在此限。

### 7. Stuck Agent Detection & Recovery

**1. Detection Signals**

| Signal | Check Command | Threshold |
|--------|---------------|-----------|
| Loop | `herdr agent read <pane> --source recent-unwrapped --lines 60` | Same tool call repeated consecutively ≥3 times with no output |
| No progress | Working >10 minutes with no deliverable or no dispatch record | — |
| Overreach | Lead edits file/writes code | — |
| Destructive edit | File contains placeholder text or line count abnormal decrease (diff backup, `wc -l`, `rg 'remains unchanged'`) | — |
| Empty pane | `herdr agent get <pane>` returns `agent_not_found` or agent is null in pane list | — |
| Stuck in dialog | Status `blocked` | — |

**2. Handling Steps (in order)**

a. **Prevention**: Before dispatching a job that modifies shared files, back up the target file (Coordinator responsibility).  
b. **Interrupt**: `herdr agent send-keys <pane> esc`, then `herdr agent wait <pane> --timeout 60000`.  
c. **Check damage**: Diff against backup; if truncated, restore deleted sections from backup.  
d. **Empty pane**: `herdr pane run <pane> moda`, wait until `herdr agent get` shows idle before dispatching.  
e. **Redispatch**: Write the handoff as a file placed at `handoff/<TaskID>-<slug>.md`; prompt only points to that file, and include the full herdr command to be executed verbatim; explicitly state “Do not load any skill”, “Do not edit files yourself” (for Lead).  
f. **Blocked**: First `herdr agent read` to inspect dialog content; do not blindly answer; if involves permissions or destructive operations, ask the user.

**3. Responsibility Division & Escalation**

- Lead, PM, SA (single-instance) stuck: Coordinator detects and handles.  
- swe-N stuck: Lead handles; after two retries still fail, close that tab and dispatch a new instance (attach original Task ID).  
- Single-instance role redispatched twice still fails: Coordinator reports to user, user decides either “change model for that pane” or “Coordinator temporarily acts as dispatch per Lead decision”.  
- All stuck incidents logged to `docs/coordination/incidents.md` (time, pane, signal, handling, result).

### 8. Rule Acknowledgement & No-Takeover
1. 每個角色收到交接單時，第一步必須 Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，並在 Received 回覆中附上 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 的 hash 與 `wc -l AGENTS.md` 行數；未附者視為未讀規範，指派者應退回。例外：review tab（非常駐工具角色，只讀審查 PR）不回報 hash 與行數，依 review 單步驟執行。
2. AGENTS.md 有變更並 commit 後，coordinator 以 `herdr agent prompt <pane> \"AGENTS.md 已更新至 <hash>，請重新 Read 後回覆 hash\"` 廣播給所有常駐角色（lead、pm、platform、sa）及執行中的 swe-N。
3. lead 實例中斷 swe-N 後，不得自行接手修改檔案；必須：(a) 保存半成品 diff 至 `handoff/backup/<TaskID>/`；(b) 關閉該 tab 或退回；(c) 指派新實例（附原 Task ID）。lead 自行編輯程式碼或交付物一律視為 §7 的「越權」訊號。
4. 違規處置：coordinator 偵測到 lead 越權時，送 esc 中斷、保存 diff、回報使用者，由使用者決定還原或保留。

---

### 9. Push Mechanism

Documenting the push mechanism for workflow automation:
- **PM updates backlog** → **prompt lead** → **lead assigns/verifies** → **SA self-driven notifies PM** → **PM sorts** → **prompts lead**
- Includes SA self-driven rule: SA works self-driven on Claude Code features, completes REQ implementation, then notifies PM to absorb into backlog

## Shared Agent Skill/Script in Repository

To promote code reuse and consistency across agent development, a shared agent skill or script is maintained in the repository under `oh-my-moda-skills` crate (or `scripts/` directory). This includes:

- A standardized **Tool trait** definition (already in `oh-my-moda-agent/src/tool/mod.rs`).
- Example implementations (e.g., `FsTool`, `BashTool`).
- Documentation on how to create new tools and register them with an agent.
- Guidelines for error handling, async execution, and JSON argument parsing.

### Current Location

- **Tool trait and base**: `crates/oh-my-moda-agent/src/tool/`
- **Example tools**: `FsTool` (file system), `BashTool` (shell commands)
- **Design document**: `TOOL_FRAMEWORK_DESIGN.md` (architectural overview)

### How to Use

1. Depend on `oh-my-moda-agent` in your crate.
2. Implement the `Tool` trait for your new tool (see `FsTool` or `BashTool` as reference).
3. Register the tool with an `Agent` instance via `agent.register_tool(YourTool::new())`.
4. The agent can then invoke your tool via the agentic loop.

### Development Workflow

- **Lead** maintains the core tool framework and ensures design consistency (decision-making).
- **SWE** implements new tools following the framework, writes unit tests, and updates documentation (implementation).
- **Test/QA** validates tool functionality, edge cases, and integrates them into automated test suites (validation).
- **Platform** may integrate tooling into CI/CD pipelines (e.g., linting, doc generation) (ops).
- All changes should be submitted via pull requests and reviewed per the swe role’s peer review process.

## Notes

- The `ommd` binary must be built (`cargo build --workspace`) before running.
- **Rust 編譯同時最多 2 個**（使用者 2026-12-08）：`~/.local/bin/cargo` → `scripts/cargo-limit.sh`（PATH 中排在 `~/.cargo/bin` 前），build／check／test／install／clippy 等先取 `~/.local/state/oh-my-moda/cargo-slots/` 的名額，滿了就排隊（stderr 印「排隊等待名額」與佔用者），cargo 結束即釋放；名額數 `CARGO_LIMIT`。不得以 `~/.cargo/bin/cargo` 繞過。
- Ensure the moda model endpoint and API key are configured via `~/.claude/settings.json` or environment variables for ommd to work.
- Currently all tabs use `moda` CLI for consistency during development（swe-ommd 例外，見 Status）.
- The lead tab focuses on architectural decisions and task assignment.
- The swe tab handles implementation and defect fixing（測試由 platform 批次執行）.
- The pm tab handles proposal writing.
- The platform tab handles environment, CI/CD, batch merge/test, deployment, and operations.
- The qa tab handles 自舉測試、使用方式實測、驗收測試（§6）.
- test tab 不使用。
- Existing Claude Code agent in tab `wD:tK` remains available for general interaction.

## Example Session

```bash
# 1. Verify Herdr
test "${HERDR_ENV:-}" = 1

# 2. Create tabs (if needed)
herdr tab create --workspace wD --label lead --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda
herdr tab create --workspace wD --label swe  --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda
herdr tab create --workspace wD --label pm   --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda
herdr tab create --workspace wD --label test --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda
herdr tab create --workspace wD --label platform --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda
herdr tab create --workspace wD --label qa   --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda

# 3. Rename tabs (optional; adjust IDs as needed)
herdr tab rename wD:tQ lead   # replace wD:tQ with actual tab ID from create response
herdr tab rename wD:tR swe
herdr tab rename wD:tS pm
herdr tab rename wD:tT test
herdr tab rename wD:tV platform
herdr tab rename wD:tW qa

# 4. Get pane IDs
herdr pane list --workspace wD   # look for pane_id under each tab

# 5. Start moda in each tab
herdr pane run wD:pT "moda"
herdr pane run wD:pV "moda"
herdr pane run wD:pW "moda"
herdr pane run wD:pY "moda"
herdr pane run wD:pZ "moda"
herdr pane run wD:p0 "moda"

# 6. (Optional) Split panes for monitoring
herdr pane split --current --direction down --cwd "$PWD" --no-focus
```

This workflow enables parallel work across roles — each swe-N in its own git worktree, merged to main by the platform batch only after build, test, and acceptance pass — with coordination via Herdr.
