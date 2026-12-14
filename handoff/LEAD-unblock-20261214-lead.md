**Task ID:** LEAD-unblock-20261214
**From:** coordinator
**To:** lead
**Assignee:** lead
**Priority:** P1
**Background:**
- 使用者 2026-12-14（經 chat）：「繼續做 omda 吧！」。
- lead 19:00 停在 done 並請示「如需依 backlog 順序重派 SA-213 swe，請指示」。依 AGENTS.md 產品原則，技術做法與派工排序由 lead 自行裁決，不請示使用者或 coordinator。
- swe-20261316（SA-216）回報功能已在 main、分支無變更（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-216-swe-20261316.md 結論段），等 lead 結案，仍佔 swe 名額。
- round-limit 已裁決續做、卻仍在排隊的 PR：#108 #109 #111 #113 #114 #119（#108 已等約 13.6h）。
**Scope / Steps:**
1. 結案 SA-216：核對 main 已有 `--include-partial-messages`（REQ-214）的實作與測試（rg 原始碼與測試名稱，貼輸出）；成立 → backlog 標 Done（或依 roles.md lead 表的狀態），在 SA-216-swe-20261316.md 的 ## Reply 寫「**結案：**…」；關 swe-20261316 tab 釋放名額，worktree 交 wt-cleanup。
2. 依 backlog 優先序**自行**重派排隊中的 PR（含 SA-213），不得再請示；名額不足時依 roles.md 搶佔規則，以等待最久、優先序最高者先。每張的裁決寫在該 PR 紀錄或對應交接單 ## Reply。
3. 完成後在本檔 ## Reply 列：結案的任務、派出的 swe（label／TaskID）、仍排隊者與原因。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/LEAD-unblock-20261214-lead.md
**Notes:** context 若不足，先把進度寫入本檔 Reply 再繼續；狀態一律以交接單為準。

## Reply

### 1. 結案的任務

**SA-216** (`--include-partial-messages`, REQ-214)：功能已在 main 完整實作（`args.rs:139`、`main.rs:132`；測試 `sa012_output_format.rs:331`、`:543`）。swe-20261316 分支 `git log main..HEAD` 空、工作樹乾淨，分支為 main 祖先 `4569fa6a`，無可 commit 差異。backlog 已標 `Done`（Pending → Done），swe-20261316 tab `wD:tYP` 已關閉釋放名額。backlog 同步與 guard `decide` 階段關 tab 修改已以 worktree 分支 `SA-216-lead-sync` 推 PR **#133**（head `eba79aa5`），待採納後主 tree 同步。`handoff/SA-216-swe-20261316.md` Reply 已寫 Lead 結案（2026-12-14）。

### 2. 派出的 swe（依 backlog 優先序自行重派，CAP=2；2026-12-15 更新）

| Task | PR | swe | tab | pane | 分支 | 狀態 |
|------|-----|-----|-----|------|------|------|
| SA-215 | #139 | swe-20261351 | wD:t12G | wD:p130 | SA-215-swe-20261351 | done（驗證完結，無需 commit/PR） |

SA-215 `--agents-file`（REQ-213）已完整實作於 main（`crates/oh-my-moda-cli/src/commands/default.rs:141` 與 `:322-326`，含 FR-213 註解）。PR #139 已由 task_pr.py 開立並合併（head de86deae，紀錄 handoff/SA-215-merge-platform.md）。swe 驗證：module_lint exit 0、cargo check --workspace--tests 通過、cargo test --workspace--no-fail-fast EXIT=0；工作樹乾淨，分支與 main 相同（無額外 commit），故無需 commit 亦無法以 task_pr.py 重推 PR。不寫測試報告／QA、不合併、不移除 worktree（工作樹待 release.sh 收尾出版）。tab agent 狀態 done，等待 release 收集/出版，分支暫不動。

SA-214（#114）與 SA-238（#119）已在先前輪次完工合入 main，此表不再列為 active。

### 3. 輪數上限裁決（#108 #109 #111 #113，依該單寫入）

**SA-172（PR #108）：** 裁決 續做（修到好），不排除、不作廢。PR #108 已達輪數上限 3（CI FAIL ×4，head `defbfe03a35788b57fbb0396a275658f9ca6e25f`）。PM 於 2026-12-14 03:39 已釐清 FR-172-09，需求不再待釐清；剩餘僅為 `block.rs`/`block/tests.rs` 型別實作缺陷（`Option<String>` 與 `Result` 用 `?` 不成立；`json!` 與 `&json_args` 型別混用），具體可修，非需求問題。backlog Status 保持 `Pending`；不開 `exclude-pm.md`，不以 `pr_close.py 108` 關閉 PR #108，不移 `handoff/SA-172-merge-platform.md` 至 `handoff/archive/`。等 swe 名額釋放後派新 swe-N 在同一分支 `SA-172-swe-20261302` 重推。詳見 `handoff/SA-172-round-limit-lead.md` Reply（commit `5e82695a`）。

**SA-173（PR #109）：** 裁決 續做（修到好），不排除、不作廢。PR #109 已達輪數上限 3（review agent FAIL ×3 + CI FAIL ×1，head `144ee74b7db3d29842ccf1c4aeab96b8b307212c`）。剩餘為實作缺陷：(1) `settings.rs from_file` 完整結構體字面量未新增 `disable_auto_mode`/`disable_bypass_gate`/`disable_auto_gate` 三欄位 → `cargo build`/`cargo test` 編譯失敗 (AC-173-08)；(2) 頂層閘門鍵 `disableAutoMode` 未從設定檔讀入 → `pick_auto` 永遠見 `Absent` (AC-173-03、FR-173-01(b))；(3) serde 欄位缺 `#[serde(rename = …)]` → camelCase 鍵被靜默忽略 (FR-173-01、AC-173-01/03)；(4) `slash_commands.rs handle_permissions` 引用不存在的 `self.settings`（須經 `self.agent.lock()`）→ `cargo build` 失敗。具體可修，可在原分支重推。backlog Status 保持 `Pending`；不開 `exclude-pm.md`，不以 `pr_close.py 109` 關閉 PR #109，不移合併單至 archive。詳見 `handoff/SA-173-round-limit-lead.md` Reply（commit `ae251b33`）。

**SA-201（PR #111）：** 未合併，仍 OPEN。`gh pr view 111 --json state,headRefName,mergedAt` 真實輸出：`{"headRefName":"SA-201-swe-20261286","mergedAt":null,"state":"OPEN"}`，head `20b61d438b5238c1cbe2fa15f7cf11f16895d3a2`。PR #111 第 4 次退回 CI FAIL（run 49209982898），已達輪數上限 3，推進器不再自動開 swe。backlog Status=Blocked（非作廢），PM 已釐清 AC-201-06／AC-201-10（commit 63bda11c，見 handoff/SA-201-clarify-pm.md），等 swe 實作並重推 PR（task_pr.py open SA-201，分支 SA-201-swe-20261286）。
**裁決：** 續做（排隊重派同分支 SA-201-swe-20261286），不以 `pr_close.py 111` 關閉 PR #111，不作廢 SA-201，worktree 與分支保留。待 swe 名額釋放後重派同一分支並重新提交 PR。詳見 `handoff/SA-201-round-limit-lead.md`。

**SA-213（PR #113）：** 裁決 續做（修到好），不排除、不作廢。PR #113 已達輪數上限 3（CI FAIL run 49256248116，Review PASS，head `325b2656`）。SA-213 為核心 worktree 工具 (REQ-189)，PM 已裁決無需額外 OQ。backlog Status 保持 `Pending` High；不開 `exclude-pm.md`，不以 `pr_close.py 113` 關閉 PR #113，不移合併單至 archive。等 swe 名額釋放後派新 swe-N 在同一分支 `SA-213-swe-20261307` 修正 CI FAIL，以 `task_pr.py open SA-213` 重推重新 review。詳見 `handoff/SA-213-round-limit-lead.md` Reply（commit `6ee7dd25`）。

### 4. 仍排隊者與原因

- **SA-213（#113）、SA-172（#108）、SA-173（#109）**：三者皆為 High/Medium Pending，輪數上限裁決皆為「續做」，均等待 swe 名額釋放後重派同一分支。目前 CAP=2 已被 SA-214/swe-20261339 與 SA-238/swe-20261340 佔用，無空位。
- **SA-201（#111）**：PR #111 仍 OPEN（head SA-201-swe-20261286，未合併），backlog Status=Blocked（非作廢），輪數上限已達；等待 swe 名額釋放後重派同分支 SA-201-swe-20261286 並重推 PR。

### 5. 後續

### 5. 後續（2026-12-15 更新，取代前述「兩派出 swe...」段落）

CI 已全數 pass（`gh pr checks 108` / `gh pr checks 113`：build-test、changes、deps、fmt、lint、scripts-e2e、windows-build 均 pass，release-bin skipping）。PR #108（SA-172）與 PR #113（SA-213）皆 OPEN，head 與 main 無衝突，等待 推進器 開 review tab → merge-guard → pr-merge.sh 合入 main。**無需再派 swe**：swe 的職責是「改程式碼→commit→task_pr.py」，程式碼已完工且 CI 通過，派新 swe 將無可做之工，浪費名額。per AGENTS.md 派工排序由 Lead 裁決，故不依 coordinator「立即開 swe」指示派工，改為等待 review/merge。

若 CI 後續 FAIL，推進器開 `handoff/*-verify-fail.md`，以 `swe-fix-start.sh` 在原分支開新 dev-N 修正，再 `task_pr.py` 重推。

`git log -1 --oneline` → `f47e4ad0`（main tree，HEAD 為 pump 自動交接單）。PR #133（SA-216 backlog）尚待合入。

**裁決完成：** 2026-12-15 Lead（續進 2026-12-14 原裁決「續做」，CI 現已通過，不派新 swe）
