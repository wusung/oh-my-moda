# 交接與派工

本檔為交接與派工規則正本（原 AGENTS.md §2 Handoff Matrix、§4 Handoff Mechanism、§4.1 派工與 Tool 使用寫法、§7 Stuck Agent Detection & Recovery）。

## 交接機制（原 §4）
- **送訊息**：`herdr agent prompt <pane_id> "<訊息>"` 送到目標角色的 pane。ommd（swe-ommd）不被 herdr 辨識為 agent：`herdr pane send-text <pane> "<訊息>" && herdr pane send-keys <pane> enter`。
  - **通道定案（PROC-msg-channel 2026-12-26）**：角色間不用 SendMessage，不另建 inbox；內容寫交接單，通知一律 `herdr agent prompt`。
  - 只是通知時**不帶 `--wait`**；回傳成功只代表已送出，不代表對方已讀。（ommd／swe-ommd 不適用本條：用上文 `pane send-text`，無 `agent prompt` 回傳碼。）
  - 回 `timeout`／`agent_prompt_stalled`：狀態未確認，不記 FAILED。先 `herdr agent get`、`herdr agent read` 查看；確認對方沒收到才由寄件者重送一次。
  - 回 `agent_blocked`：沒有送出。不得代按對方的對話框；本輪結束前重送一次。
  - 重送後仍無法確認：在該單 Reply 寫一行 `**通知狀態未確認：** <pane> <時間> <回傳碼>`（只在異常時寫，正常通知不寫，避免干擾 work_audit 的進展判斷）。
- **交接單（Rule 5）**：內容一律寫成檔案 `handoff/<TaskID>-<slug>.md`，派工只送 `herdr agent prompt <pane> "請執行 <交接單絕對路徑>"`。
  - 一律用**絕對路徑**（接收方 cwd 與 worktree 不同，相對路徑會找錯檔）；送出前先 `ls` 確認存在；禁止 prompt 自己的 pane。違規 prompt 由 PreToolUse hook `scripts/hooks/herdr-prompt-guard.sh` 擋下。
  - 一律寫在專案根目錄 `/home/ubuntu/Workspace/oh-my-moda/handoff/`；寫到 `oh-my-moda/handoff/`、`oh-my-moda/docs/coordination/` 會被 `path-typo-guard.sh` 擋下。
  - 推進器（規則 11）每 5 分鐘自動 commit `handoff/` 頂層新增／修改的交接單，各角色不必自行 commit 交接單。
- **交接單範本**（Steps 寫法見下節 A.2）：
```
**Task ID:** <ID>
**From:** <角色>
**To:** <角色>
**Assignee:** <swe-N 或角色>
**Background:** <脈絡>
**Scope:** <範圍>
**Acceptance Criteria:** <可量測條件>
**Artifact Location:** <絕對路徑>
**Steps:** 編號步驟；每步寫「用哪個 tool、對哪個絕對路徑、做什麼、完成的證據」
1. Read <絕對路徑> offset N limit M
2. Edit 同檔：old_string 從步驟 1 的 Read 輸出逐字複製 1～3 行
3. Bash：git -C <worktree> commit -m "<TaskID>: <說明>" -- <檔案…>，貼真實輸出（commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS；本機不跑 cargo，全套由 CI 跑）
**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow、rust-build-hygiene 例外）

## Reply
```
- **產出物位置**：設計／架構 `docs/architecture/`；提案／需求 `docs/requirements/`；SA 需求 `oh-my-moda/docs/requirements/sa/`；程式碼 各 crate 的 `src/`；測試 `tests/` 與 `docs/test-reports/`；平台／CI `ci/`、`infra/`；QA／稽核 `docs/qa/`；coordinator 紀錄 `docs/coordination/`；交接單 `handoff/`。
- **確認收到**：接收方以同樣的 herdr 機制回一則短訊，含 Task ID 與狀態（`Received`／`Needs Clarification`／`Accepted`）。
- **結案標記**（單一定義 `scripts/py/close_marker.py`）：在 Reply 區另起一行寫 `**Done：** <摘要>`；寫在清單項目開頭或句號之後（`- …。**Done：** …`）也認（2026-12-27）。清單裡的 `**完成：**` 是逐項進度，不算結案。只做完自己那部分、還有別人要接 → 不寫 Done，寫 `待 <角色>：<事項>`。
- **Done 稽核**：coordinator 巡邏每 24 小時執行 `scripts/done-audit.sh`，對 backlog 標 Done 的 swe 任務逐項核對事實：main 上的程式碼 commit、測試報告、QA 報告、無殘留分支、已經合入（task PR 紀錄 `handoff/<ID>-merge-platform*.md`／archive 已合入或 release tag 含該任務；舊流程看 `docs/integration/`）、已實際部署、驗收判定 PASS（qa 實測、PM 判定）；並隨機抽 1 項交 lead 獨立抽審（§4.2 D）。結果寫 `docs/coordination/done-audit.md`；不一致項目由 lead 決定改回 In Progress 或附理由維持（裁決寫 `docs/coordination/done-audit-decisions-<日期>.md`，表格含「ID」欄、檔內寫「對象：…done-audit.md（<報告時間>…）」；之後同一 ID 的 ❌ 沒有新增欄位就不再計入、不再通知，2026-12-23）。swe 宣稱完工不等於完工。

## 派工與 Tool 使用寫法（原 §4.1）
所有角色互相派工皆適用。

**A. 派工方（寫交接單／prompt 的人）**
1. prompt 只放一句 `請執行 <交接單絕對路徑>`；內容全部寫在交接單，不在 prompt 塞長說明。
2. `Steps` 每步寫成「tool＋絕對路徑＋動作＋證據」，不寫抽象目標。
   - ✅ `1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-036-swe-29/oh-my-moda/crates/oh-my-moda-cli/src/main.rs offset 290 limit 40`
   - ✅ `2. Edit 同檔：old_string 從步驟 1 的 Read 輸出逐字複製 1～3 行`（新建交接單用 Write、回 Reply 區用 Edit）
   - ✅ `3. Bash：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 2>&1 | tail -3，貼真實輸出`
   - ❌ `補完 daemon 功能並測試`（沒有 tool、路徑、證據）
3. 一張交接單一個 Task ID；步驟 ≤ 7 步，超過就拆成多張。
   - **派工單 Task ID 核對**（2026-12-20 TASKID-REQID-mismatch：`SA-121`／`SA-122` 派工單把 REQ-121／REQ-122 當 Task ID，實作的其實是 SA-130／SA-131，backlog 狀態錯置）：派給 `swe-<n>`／`rel-swe-<n>`／`swe-ommd` 的交接單，Task ID 必須是 backlog 第一欄的 ID（**不是 REQ 編號**），單上引用的 REQ（`REQ-<n>`、`REQ-<n>-<slug>.md`）至少一個須是 backlog 該列記載的 REQ（Item 欄的 `REQ-<n>`＋Item／Notes 欄的 REQ 檔名；sa/ 有同號不同檔，兩邊都有檔名時檔名也須相同）。先 `rg -n "REQ-<n>-" <backlog>` 找到 REQ 所屬的列再取 ID。`scripts/py/dispatch_check.py` 核對：`herdr-prompt-guard.sh` 在 `herdr agent prompt`／`herdr pane send-text`（swe-ommd）帶派工單絕對路徑時擋下 REQ 不符或 ID 不在 backlog（理由附正確 Task ID）；`swe-redo-start.sh` 派工前同樣核對（不符 → 不開 tab、記 `.redo-<ID>`），REQ 檔改由 `dispatch_check.py req-file` 取該列記載的檔名；`swe-fix-start.sh` 只警告（ID 沿用已派過的 PR）。豁免：`<backlog ID>-…` 子單（修正、backport、defect）、`RELEASE-*`／`REGRESS-*`／`DEVELOP-REGRESS-*`／`MAIN-CI-fail-*`／`TASKPR-*`／`INTEGRATE-*`／`*-backport-*`。新工作不在 backlog → 先請 PM 登錄再派。
4. 寫明分支／worktree 的**實際名稱**（`git worktree list` 查到的），不讓接收方推測或另建。
5. 送出前 `ls <交接單絕對路徑>` 確認存在；目標 pane 用 `herdr pane list --workspace wD` 查，不得是自己。

**B. 執行方（收到交接單的人）**
1. 每個動作都必須是**真的 tool 呼叫**（Bash／Read／Edit／Write）。回覆中寫 `<bash>`、`<read>`、`<edit>`、`<command>` 等標籤或貼指令文字＝**沒有執行**；Stop hook `scripts/hooks/unexecuted-cmd-guard.sh` 擋下。
2. **Edit 前必先 Read**（使用者 2026-12-10 移除 codemod，回到 Claude Code 原生 Edit／Write）：`old_string` 只能從同一輪 Read 輸出逐字複製（不含行號），取 1～3 行唯一片段；禁止憑記憶或自行改寫。Edit 回 `String to replace not found` → 重新 Read 再試，不得改成文字輸出或宣稱已修改。
3. 宣稱「已完成／已送出／已通知／已 merge」時，同一回覆必須附對應 tool 的真實輸出（`git log -1`、`git diff --stat`、`herdr agent prompt` 回傳的 JSON、`ls`）。無輸出＝未完成。
4. 數字、檔案行數、hash、測試結果一律從 tool 輸出複製，不得估計或補寫。
5. 交接單不清楚：回 `Needs Clarification` 並列出缺什麼，不猜任務內容（例：不得把 SA-037 解讀成別的 REQ）。
6. 不載入任何 skill（例外：專案 skill `.claude/skills/oh-my-moda-workflow`，查角色、流程、出版、防護、腳本時可讀；`rust-build-hygiene`，寫或改 Rust 測試、建置設定時可讀；產品原則以 AGENTS.md 為準，流程細節以本 skill 的 reference 檔為準）；不 prompt 自己；回覆派工方同樣遵守 A.1、A.5。
7. **主 working tree（`/home/ubuntu/Workspace/oh-my-moda`）commit 只提交自己改的檔案**：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "<msg>" -- <自己的檔案…>`（新檔先 `git add <該檔>`）。**禁止 `git add -A`、`git add .`、`git commit -a`**（主 tree 同時有其他角色未完成的改動，整批提交會帶走別人的半成品）。看到不屬於自己的改動：不提交、不 revert，交給 coordinator。
8. **coordinator（wD:p12）只收三種訊息**：
   - ① 回答 coordinator 本人的問題，開頭 `【回覆 coordinator】`；
   - ② 需要使用者決策／資源（權限、破壞性操作、實例上限），開頭 `【上報使用者】`；
   - ③ 部署 PASS 後由 **rel-pm**（出版專用臨時 tab，推進器規則 14 開；2026-12-10）寫好 changelog 並以 `scripts/py/announce.py <tag>` 送的 `【版本更新】`（版本、changelog 本節全文、教學段落與下載方式；直接 `herdr agent prompt` 送會被擋，release.md）。
   - 進度、完工、驗收結果**只通知 lead 一次**，不另送 coordinator（coordinator 以推進器的事實核對掌握進度）。其他送往 wD:p12 的 prompt 由 `herdr-prompt-guard.sh` 擋下；被擋時不要重送，直接結束本輪。

## 收到交接單
1. Read AGENTS.md，再依它的「讀取順序」Read `reference/handoff.md`（§4.1）與 `reference/roles.md` 自己角色那一節；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h`（repo 版本，涵蓋 AGENTS.md 與 skill）與 `wc -l AGENTS.md`（review tab 例外）。
2. 依上節 B.1～B.8 執行。

## 交接矩陣（原 §2）
| From → To | 觸發條件 | 交付物 | 接收／驗證 |
|---|---|---|---|
| PM → Lead | 提案可做技術審查 | 提案、範圍、驗收條件 | Lead 核准或退回釐清 |
| Lead → swe-N | 設計核准；任務指派給特定 swe-N，檔案／crate 歸屬明確 | 設計規格、工具／框架決策、架構圖 | swe-N 回 Received 並開工 |
| Lead → Architect | 跨模組設計題目、同一處反覆失敗、需要比較方案 | 題目、限制、已試過的做法 | architect 回 Received，結論寫在 Reply |
| Architect → Lead | 設計或審查完成 | 建議、理由、被排除的方案、驗證方式 | Lead 採用或退回並寫理由 |
| Lead → SA | 指派分析批次 | 分析批次 | SA 回 Received 並開始分析 |
| Lead → PM | 設計決策影響範圍 | 設計決策紀錄、更新的架構 | PM 視需要更新提案 |
| Platform → swe-N | 環境就緒／部署結果 | 環境資訊、build／deploy／install 結果 | swe-N 確認 build |
| SA → PM | 需求批次完成 | 更新的 proposal／backlog | PM 更新 proposal／backlog 並回覆 Lead |
| swe-N → task PR | 改完程式碼、本機 cargo check／test 通過並 commit | 在任務 worktree 內 `task_pr.py open <ID>`：開／更新 task 或 fix PR，腳本寫 PR 紀錄 `handoff/<ID>-merge-platform.md`（含 BODY_MARK；批次略過） | 推進器以 `swe_facts` 核對後關 swe tab；規則 10b-pr 開 review、pr-merge.sh 合併 |
| 推進器 → swe-N（衝突） | task／fix PR 與 main 衝突、沒有負責的 swe tab | `handoff/<ID>-verify-fail.md` 追加衝突退回段（`**退回原因：** 衝突`，實作缺陷） | 規則 10 以 swe-fix-start.sh 開 swe；swe_facts 判 conflict：`git merge main`、解衝突、重推 |
| 推進器 → platform（通知） | task／fix PR 被退回或合併失敗 | 一行通知（只記錄、不動作） | 收尾時記入 `docs/qa/<ID>.md` |
| pr-merge.sh → platform | task／fix PR 合入 main | `handoff/PR-<n>-done-platform.md` | platform 收尾（CI 結果、test-reports、qa、清理、通知 lead），Reply 寫 `**收尾完成：**` |
| 推進器 → triage（main CI） | 合入後 main 的 CI 相對合併前是新失敗 | `handoff/MAIN-CI-fail-<sha12>-triage.md`（不自動 revert） | triage 裁決修正或 revert（都走 PR）；修正 → 寫 `handoff/MAIN-CI-fail-<sha12>-verify-fail.md`，推進器規則 10 自動以 swe-fix-start.sh 從 origin/main 開 worktree、名額 CAP+1（lifecycle.md §3.11） |
| migrate_merge_tickets.py → Lead | coordinator 執行 `--apply`，有未轉換的積存合併單 | `handoff/MIGRATE-<YYYYMMDD>-lead.md`（不存在／已合入／無法轉換／待裁決） | lead 逐項裁決，Reply 寫 `**裁決完成：**` |
| 推進器 → Platform | 待驗證合併單累積一段時間（或無 swe 在開發） | `handoff/BATCH-<id>-platform.md` | platform 跑一輪批次 |
| Platform → main | 批次中 PASS 的任務 | 測試報告、QA 報告、`batch-done.sh` 開 PR；review 通過後推進器背景重跑 batch-done.sh 合入 main、worktree 已清理、`docs/batches/<id>.md` | batch-done.sh 觸發 release.sh |
| 推進器 → review | 批次 PR 等 review、目前 PR head 沒有成立的判定 | `scripts/review-start.sh` 產生 `handoff/PR-<n>-review.md` 與 `docs/coordination/.review/PR-<n>/` 審查資料，開 review tab | review 在 Reply 區寫判定；pr-merge.sh 驗證判定成立後處理 PR |
| review → swe-N／PM | review agent FAIL（逐任務清單） | pr-merge.sh 寫／追加 `handoff/<TaskID>-verify-fail.md`（分類照清單）、PR 加 label＋結構化留言；batch-abandon.sh 撤下批次 | 實作缺陷 → 推進器開 swe-N；需求待釐清 → PM 走 CLARIFY（協同 SA） |
| 使用者 → PM（PR 退回） | 使用者 Close／Request changes（task／fix：只算此 head 上的）／加 label `review-fail`，或 review 清單無法採用 | `handoff/PR-<n>-review-fail-pm.md`（review 意見以 > 引用；task／fix 依 head 各一段，新 head 再退回追加並重新通知） | PM 裁決：修正（寫 verify-fail）／放行（Reply 寫 `**放行：** <head>`）／撤下；最後一行 `**裁決完成：** <head> <日期>`（批次：推進器撤下批次） |
| Platform → dev-N | 批次中 FAIL 的任務 | `handoff/<TaskID>-verify-fail.md`（推進器推給原 dev-N；原 dev-N 不在才推 lead） | dev-N 修正後重交合併單，下一輪再驗 |
| Platform → 部署 | 批次 PASS 並合入 main | `scripts/batch-done.sh <id>` → release.sh（release 分支 build＋test）＋deploy-ommd.sh（候選版 vX.Y.Z-rc.N） | Lead 標 Deployed；dev-N 收下一輪或 close |
| release.sh → Lead／rel-triage | 出版 PASS／FAIL | PASS：候選版 vX.Y.Z-rc.N、本版 Task ID、`docs/releases/vX.Y.Z-rc.N.md`（通知 lead）；FAIL：`handoff/RELEASE-fail-vX.Y.Z-rc.N-triage.md`（出版專用臨時 tab rel-triage，`rel_start.py` 開；卡出版優先；檔名沿用 `-triage`） | Lead 標 Deployed；rel-triage 依單上預設做法派修正（2026-12-09 起：先 `backport-register.sh <TaskID> <X.Y.Z>` 從最新 rc（無 rc 則切點）在本線修（派 rel-swe-<n>）→ `--seal`；同一修正從 main 開 `RELEASE-v<X.Y.Z>-<slug>` `cherry-pick -x` 走一般批次 forward-merge；不得夾帶 `.github/`、`scripts/`、整檔格式化，見 release.md「候選版」第 4 點） |
| Platform／deploy-ommd.sh → triage | 部署 FAIL（已 `--rollback`） | `handoff/<TaskID>-deploy-fail.md`（推進器規則 3 推 triage） | triage 決定修正方式並指派新 swe-N（附原 Task ID） |
| 推進器 → triage（MERGE-UNKNOWN） | 合併單無法判定持續 30 分鐘 | `handoff/MERGE-UNKNOWN-procedure-lead.md`（檔名沿用） | triage 作廢（移 `handoff/archive/`）或補 `**Worktree:**` 欄續做 |
| Coordinator ↔ 所有角色 | 需要釐清或狀態更新 | 釐清請求、狀態更新、會議紀錄 | 該角色回覆並更新產出物 |
| swe-N → Lead（缺陷） | 實作中發現缺陷 | 缺陷報告、重現步驟 | Lead 評估對設計的影響並指示修正 |
| Platform → Lead（基礎設施） | 環境／CI 問題影響 build | 事件描述、log、影響評估 | Lead 決定架構或流程上的緩解 |

## 卡住的 agent（原 §7）
**偵測訊號**
| 訊號 | 檢查 | 門檻 |
|---|---|---|
| 迴圈 | `herdr agent read <pane> --source recent-unwrapped --lines 60` | 同一 tool 呼叫連續 ≥3 次且沒有輸出 |
| 無進度 | — | 工作 >10 分鐘，沒有產出也沒有派工紀錄 |
| 工作無進展（agent 有反應但工作沒動） | `python3 -I scripts/py/work_audit.py --root /home/ubuntu/Workspace/oh-my-moda report`（唯讀；推進器規則 15 每輪自動跑） | 未結工作項超過門檻沒有進展（STALE：交接單／合併單／PR／待派工 60 分、出版阻斷 30 分）或沒有負責者（ORPHAN）。agent 閒置不代表沒事：以工作項的事實（Reply、衍生單、PR、commit）判斷 |
| 越權 | — | Lead 編輯檔案／寫程式碼 |
| 破壞性編輯 | diff 備份、`wc -l`、`rg 'remains unchanged'` | 檔案含佔位文字或行數異常減少 |
| 空 pane | `herdr agent get <pane>` | 回 `agent_not_found`，或 pane list 中 agent 為 null |
| 卡在對話框 | 狀態 | `blocked` |

**處理步驟（依序）**
- a. **預防**：派工會改共用檔案前，先備份目標檔（coordinator 負責）。
- b. **中斷**：`herdr agent send-keys <pane> esc`，再 `herdr agent wait <pane> --timeout 60000`。
- c. **檢查損害**：與備份 diff；被截斷就從備份還原刪掉的段落。
- d. **空 pane**：`herdr pane run <pane> moda`，等 `herdr agent get` 顯示 idle 再派工。
- e. **重派**：交接單寫成 `handoff/<TaskID>-<slug>.md`，prompt 只指向該檔，並附要逐字執行的完整 herdr 指令；明寫「不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene）」，對 Lead 另寫「不要自己編輯檔案」。
- f. **blocked**：先 `herdr agent read` 看對話框內容，不盲目回答；涉及權限或破壞性操作 → 問使用者。

**責任與升級**
- Lead、PM、SA（單一實例）卡住：coordinator 偵測與處理。
- swe-N 卡住：Lead 處理；重試兩次仍失敗 → 關該 tab，派新實例（附原 Task ID）。
- 單一實例角色重派兩次仍失敗：coordinator 上報使用者，由使用者決定「該 pane 換模型」或「coordinator 依 Lead 決策暫代派工」。
- 工作無進展（推進器規則 15，reference/automation.md）：STALE 先推負責角色；推過仍逾時 ≥2 倍門檻（或 ≥4 倍）→ 【回覆 coordinator】，coordinator 依上列步驟查該角色是否卡住、單是否該結案或轉交；ORPHAN 直接交 coordinator 指定負責角色（hold-batch 下沒有 task PR 的合併單：跑 `scripts/py/migrate_merge_tickets.py` 或交 lead；無機制的 PR），不得放著。有對應 task PR 的合併單（PR 紀錄）歸該 PR 的負責方，不算 ORPHAN。
- 所有卡住事件記在 `docs/coordination/incidents.md`（時間、pane、訊號、處理、結果）。

## 前置欄位（派工前置；D-448 Lead 裁決 2027-01-01）

`handoff/<TaskID>-lead.md` 內第一個以 `**前置：**` 開頭的行是唯一依據，只解析到第一個「。」為止，之後是說明：

- 值為 `無`，或以「、」分隔的 Task ID／`#PR 編號`。沒有這一行＝無前置；有這一行但解析不出 ID 也不是 `無`＝未滿足。
- `Task ID`：有已合併的 `<ID>-<後綴>` PR（head 分支以 `<ID>-` 開頭）且沒有 OPEN 的 `<ID>-<後綴>` PR 才算滿足。
- `#PR`：該 PR 已合併才算滿足；GH 查詢失敗視為未滿足。
- 未滿足 → `scripts/py/swe_ommd_dispatch.py` 派工時跳到下一張。只寫在 Reply 不算，必須寫在 `handoff/<TaskID>-lead.md` 這一行；格式同一 PR 與程式碼一起進 `reference/handoff.md`。

## 上報使用者的條件
只有：權限、破壞性且不可逆（刪使用者資料、改寫歷史、碰遠端）、資源上限（實例數）、合約成本。需求範圍與技術細節由 PM／Lead 自己決定，不列「待使用者裁決」。
