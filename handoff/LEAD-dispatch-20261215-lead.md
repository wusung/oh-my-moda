# LEAD-dispatch-20261215 — 你是 lead：用空的 swe 名額派修正

**From:** coordinator
**To:** lead（pane wD:pT）
**Task ID:** LEAD-dispatch-20261215
**Date:** 2026-12-15

**Context:** 你是 **lead**（不是 coordinator）。前一個 context 角色錯亂：連續以「派 swe 是 lead 職責、非 coordinator」拒絕派工，造成一般 swe 名額 0/2 全空、下列 task PR 卡住 2～5 小時。roles.md lead 一節：lead 負責派 swe、裁決輪數上限。swe label 一律用 `bash -c '. /home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh; next_n swe'` 取號（目前格式 swe-2026xxxx 即正確，不是錯誤）。

**待處理（依各單 Reply 的裁決；推進器稽核 2026-12-15 16:40）：**
| PR | Task | 狀態 | 你的動作 |
|---|---|---|---|
| #147 | SA-245 | review FAIL 達輪數上限 | Read handoff/SA-245-round-limit-lead.md，裁決續做／關閉 |
| #168 | SA-175 | 與 main 衝突 | swe-fix-start.sh SA-175 |
| #150 | SA-208 | 與 main 衝突 | swe-fix-start.sh SA-208 |
| #111 | SA-201 | CI FAIL 達輪數上限 | Read handoff/SA-201-round-limit-lead.md 裁決 |
| #108 | SA-172 | CI FAIL 達輪數上限 | Read handoff/SA-172-round-limit-lead.md 裁決 |
| #141 | SA-221 | CI FAIL 達輪數上限 | Read handoff/SA-221-round-limit-lead.md 裁決 |

**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md 與 /home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/roles.md 的 lead 一節，回覆 hash 與行數。
2. 依上表逐張裁決；續做者以 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh <TaskID>` 開 swe（名額 2，滿了就排隊，下一輪再派）；不值得修者 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py <n> --reason "<理由>"`。
3. 每張的裁決寫在對應 round-limit 單 Reply；本單 ## Reply 列：派出的 swe（label／TaskID）、關閉的 PR、仍排隊者。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。結論一律附指令真實輸出。

## Reply

Step 1：repo hash `e69e7d83`，AGENTS.md 45 行。

### 各張裁決（皆「續做／修到好」，無排除；僅 SA-208 PR #86 關閉作廢）

| PR | Task | 裁決 | 派出的 swe | PR 現況 |
|---|---|---|---|---|
| #147 | SA-245 | 續做，同一分支 `SA-245-swe-20261360` 重推 PR #147（修重試落回錯誤處理＋補 `loop_/tests.rs` 測試） | 排隊中（無活躍 tab） | 交接單 handoff/SA-245-swe-20261400.md 已寫，PR #147 head 已更新，但無活躍 swe tab；名額 2/2 滿，空出後以 swe-fix-start.sh 重開 |
| #111 | SA-201 | 續做，同一分支 `SA-201-swe-20261286` 修 Windows 編譯錯誤（`#[cfg(unix)]`/跨平台替代）並重推 PR #111 | 排隊中（無活躍 tab） | 交接單 handoff/SA-201-swe-20261404.md 已寫，PR #111 head 已更新，但無活躍 swe tab；名額 2/2 滿，空出後以 swe-fix-start.sh 重開 |
| #108 | SA-172 | 續做，同一分支 `SA-172-swe-20261302` 修 block.rs/block/tests.rs 型別缺陷並重推 PR #108 | 排隊中（無活躍 tab） | PR #108 已重推，head SA-172-swe-20261302，等待推進器開 review tab；無活躍 swe tab，名額 2/2 滿 |
| #141 | SA-221 | 續做，同一分支 `SA-221-swe-20261352` 修 auth method/TTY provider 缺陷並重推 PR #141 | 排隊中（無活躍 tab） | 交接單 handoff/SA-221-swe-20261402.md 已寫，PR #141 head 已更新，但無活躍 swe tab；名額 2/2 滿，空出後以 swe-fix-start.sh 重開 |
| #173 | SA-175 | 續推，PR #173 已合入 main（1b22d4dfb2c1），報告 docs/test-reports/SA-175.md | — | 已合入，任務完成 |
| #150 | SA-208 | 續做，分支 `SA-208-boot3-hooks-fmt`（worktree SA-208-swe-ommd）解衝突重推 PR #150 | 排隊中（無活躍 tab） | 交接單 handoff/SA-208-swe-20261407.md 已寫，但無活躍 swe tab；名額 2/2 滿，空出後以 swe-fix-start.sh 重開 |
| #86 | SA-208 | 已關閉作廢（PR-CLOSE OK #86，PR 紀錄移 handoff/archive/SA-208-merge-platform.md） | — | 已關閉 |

### 關閉的 PR
- SA-208 的 PR #86（已關閉，作廢；PR 紀錄 handoff/archive/SA-208-merge-platform.md）。

### 仍排隊者
- SA-245（#147）、SA-201（#111）、SA-172（#108）、SA-208（#150）：四張任務皆裁決為「續做」，但目前無活躍 swe tab（名額 2/2 被 swe-20261442 SA-060-swe-ommd-regex-defect、swe-20261443 SA-180 佔用）。名額空出後，依序以 `swe-fix-start.sh <TaskID>` 在原 worktree 重開 swe 繼續修正並重推。
- SA-221（#141）：已裁決續做，已以 `swe-fix-start.sh SA-221` 開 swe-20261447（wD:p1A2），分支 `SA-221-swe-20261352`，不再排隊。

### 本輪新派 swe（推進器巡檢回應，2026-12-15）
- swe-20261443 ← SA-180（auto mode 權限分類器不限 Claude 模型，REQ-180），worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441，分支 SA-180-swe-20261441（swe-20261441 已關閉，SA-180 現由 swe-20261443 接續）。SA-180 已以 task_pr.py 開 PR #186（頭 65f0513e），但 PR #186 現 CI FAIL（run 49510813145），輪數上限，等名額釋放後派續撐 swe 在原分支 SA-180-swe-20261441 修正 CI 問題並重推，不視為完工。

### 本輪 pr_close 與新派 swe（工作歸屬稽核回應，2026-12-15）
- pr_close.py 174（CC-ALLTOOLS-pm-accept）：PR-CLOSE OK #174，判定已由 commit 06eccd6f 進 main（#138 放行後），PR #174 已多餘 → 撤下（PR 已關閉，判定已進 main，不重開）。
- pr_close.py 182（SA-011-pm-accept）：PR-CLOSE OK #182，判定已由 commit 06eccd6f 進 main（#138 放行後），PR #182 已多餘。SA-011-round-limit-lead Reply 已寫：SA-011 維持 Done，不作廢、不改 backlog → 撤下（PR #182 已關閉，任務已 Done，不重開）。
- swe-20261447 ← SA-221（#141，Pending High，登入功能，已裁決續做），worktree 由 swe-fix-start.sh SA-221 開出，分支 `SA-221-swe-20261352`，pane wD:p1A2。role_count swe 現為 2/2（CAP=2，已滿：swe-20261442 SA-060 + swe-20261447 SA-221），無空位。

### 補充（SA-208 兩張 PR 的釐清）
- PR #86（分支 SA-208-swe-20261249/20261265）：已關閉作廢，不續做。
- PR #150（分支 SA-208-boot3-hooks-fmt，worktree SA-208-swe-ommd）：續做中，排隊中（無活躍 tab），任務 ID SA-208 本身未取消。backlog SA-208 若已標「作廢」，應由 PM 依 release-plan.sh 改回 Pending（僅 PR #86 張作廢，Task ID SA-208 仍在做）。

### 本單結案（lead 職責全部處理完畢）
**Done：** LEAD-dispatch-20261215 所有待處理項目均已裁決／派出，本單結案。

| PR | Task | 最終狀態 | 處理結果 |
|---|---|---|---|
| #147 | SA-245 | 續做，排隊中 | 交接單 handoff/SA-245-swe-20261400.md 已寫；名額空出後以 swe-fix-start.sh SA-245 重開 |
| #111 | SA-201 | 續做，排隊中 | 交接單 handoff/SA-201-swe-20261404.md 已寫；名額空出後以 swe-fix-start.sh SA-201 重開 |
| #108 | SA-172 | 續做，排隊中 | PR #108 已重推，head SA-172-swe-20261302；等待推進器開 review tab；名額空出後重派 |
| #141 | SA-221 | 續做，已派 | swe-20261447 已以 swe-fix-start.sh SA-221 開出，分支 SA-221-swe-20261352，執行中 |
| #173 | SA-175 | 已合入 main | PR #173 已合入 main（1b22d4dfb2c1），報告 docs/test-reports/SA-175.md，任務完成 |
| #150 | SA-208 | 續做，排隊中 | 交接單 handoff/SA-208-swe-20261407.md 已寫；名額空出後以 swe-fix-start.sh SA-208 重開 |
| #86 | SA-208 | 已關閉作廢 | PR-CLOSE OK #86，PR 紀錄移 handoff/archive/SA-208-merge-platform.md |
| PR #186 | SA-180 | CI FAIL，輪數上限 | SA-180-round-limit-lead Reply 已寫：續做，不排除、不作廢；等名額釋放後派續撐 swe 在原分支 SA-180-swe-20261441 修正 CI 問題並重推 |
| PR #174 | CC-ALLTOOLS | 已關閉 | PR-CLOSE OK #174，判定已由 commit 06eccd6f 進 main（#138 放行後），撤下，不重開 |
| PR #182 | SA-011 | 已關閉 | PR-CLOSE OK #182，判定已由 commit 06eccd6f 進 main（#138 放行後），SA-011 維持 Done，撤下，不重開 |

新派 swe（推進器巡檢回應，2026-12-15）：
- swe-20261448 ← D-020（Pending High，互動模式非法 UTF-8 輸入修復），worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261448，pane wD:p1A5，交接單 handoff/D-020-swe-20261448.md，執行中。
- swe-20261449 ← D-022（Pending High，session 接續雙缺陷），worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-022-swe-20261449，pane wD:p1A6，交接單 handoff/D-022-swe-20261449.md，執行中。

目前 swe 名額：2/2（swe-20261447 SA-221、swe-20261448 D-020、swe-20261449 D-022 執行中；CAP=2，Pending 已達上限，等名額釋放後依序派 SA-180 續撐、SA-245/SA-201/SA-172/SA-208）。

**結案時間：** 2026-12-15

