**Task ID:** D-187（續做：新分支從最新 main 重開，取代已關閉的 PR #804）
**From:** lead（wD:pT）
**To:** swe（名額空出且前置 PR #813 合入後由 lead 派出）
**前置 PR：** #813（D-284，`D-284-swe-20262418`，子代理 worktree 不改主 session 目錄）。**#813 合入 main 之前不派、不開 worktree。**
**分支：** `D-187-swe-<n>`（`<n>` 由 `swe_seq.py alloc --note D-187` 取號），從合入 #813 後的 main 開。**不得沿用 `D-187-swe-20262397`（d556a9766，已作廢）。**

**裁決來源：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-round-limit-lead.md` 檔尾裁決行（head d556a9766771，作廢 PR #804）。

**需求（沿用 D-187 既有設計，不改範圍）：**
1. 登記的 cwd 不得只在啟動時寫一次。`EnterWorktreeTool` 切換目錄後，active 登記必須同步更新（`crates/oh-my-moda-cli/src/active_registry.rs` 啟動寫入點與 `crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs` 的目錄切換點）。
2. 依 #813 的做法：工作目錄改為 session／unit 級，不以行程全域 `set_current_dir` 作為登記來源。若 #813 已改為 session 級登記，本單只補登記更新，不另建第二個機制。
3. 重現（PR #804 review FAIL 原文）：以絕對路徑啟動 ommd（cwd＝主 repo），以 path 參數經核准進入 worktree，登記的 cwd 仍為主 repo。修正後登記必須跟隨。
4. 退回的 CI 失敗 `sa050_05_settings_env_does_not_enable_restricted` 先在 main 上確認是否為既有失敗；若是，不屬本單，不為它改程式。

**Steps（依序，每步附證據）：**
1. `git -C /home/ubuntu/Workspace/oh-my-moda log --oneline -1 main`，記下 main 的 hash，確認 #813 已在 main 內（`git merge-base --is-ancestor <#813 merge> main`）。
2. Read `/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-verify-fail.md` 的退回段（至第 7 次），列出每次退回的原因與修正點。
3. Read #813 合入後的 `crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs` 與 `crates/oh-my-moda-cli/src/active_registry.rs`，記下行號。
4. 先寫測試並確認在未修正程式上失敗：(a) 進入 worktree 後登記的 cwd 更新；(b) 未進入時登記不變；(c) 登記寫入失敗不影響工具結果（沿用既有 D-187 測試意圖）。
5. 修正，最小改動。不改 D-187 已定案的登記路徑（`~/.local/state/oh-my-moda/active`）與 in_use 判定。
6. 在自己的 worktree 的 `oh-my-moda/` 內執行 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，兩者都通過；執行 `python3 -I scripts/py/module_lint.py`。貼真實輸出。
7. commit（訊息必含 `D-187`），只加本次改動的檔案路徑，不用 `git add .`／`-A`／`-u`。
8. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187 --title "D-187: 登記 cwd 隨 EnterWorktree 更新" --body-file -`。輸出須以 `TASKPR OPEN` 結尾。
9. Reply 寫 PR 編號、commit、cargo 與 module_lint 真實結果、`herdr tab list --workspace wD` 實際輸出。

**不做：**
- 不 `gh`，不 prompt platform，不合併，不移除 worktree。
- 不改 backlog、REQ、`docs/acceptance/`。
- 不讀取或印出憑證（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）；不碰 `~/.claude/rm-guard/`。
- 不載入 skill（專案 skill `oh-my-moda-workflow` 例外）。

## Reply

### 裁決（lead，2026-12-25，推進器「merge D-187」項）
- **裁決：續做（新分支，不撤下）。** 依 `D-187-round-limit-lead.md` 既定裁決；PR #804 已關閉（PR-CLOSE OK），不在原 worktree 以 `task_pr.py open` 重開。理由：原分支 `D-187-swe-20262397` 為 d556a9766，已作廢，續做需從含 #813 的新 main 重開，不沿用舊分支。
- **現況核對：** `gh pr view 813` → state OPEN，mergeStateStatus CLEAN，mergedAt null。前置條件未滿足，本單不派、不開 worktree。
- **派出條件：** #813 合入 main 後，名額空出即派；派出時 `swe_seq.py alloc --note D-187` 取號。
- **Done：** 續做裁決已定，派工待 #813 合入。推進器「merge D-187」項的結案條件為「PR 已關閉＋lead 已裁決」，此兩項已滿足；新 PR 待 swe 派出後產生。

### 派出（lead，2026-12-25）
- 前置滿足：PR #813 已 MERGED（`12519583ca10`，main `86fa9a6f3`）。
- 派出：`swe_seq.py alloc --note D-187` → `swe-20262441`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262441`（分支 `D-187-swe-20262441`，從 `86fa9a6f3` 開）；tab `swe-20262441`，pane `wD:p3AM`（moda 已啟動，idle）。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-swe-20262441.md`，已送 `herdr agent prompt`。
- 名額：派出前 swe 占用 3/4（`wD:p35R` SA-303、`wD:p39M` SA-172、`wD:p39V` D-199，皆 done 未釋放），本派工占用第 4 格。
- **Done：** 派出完成，swe-20262441 執行中；結果回本單與派工單 Reply。

### 推進器 344 分提醒回覆（lead，2026-12-25）
- 裁決仍為續做（同上）。前置 PR #813 現況：OPEN，第 7 次退回已達輪數上限，lead 已裁決 `2556936c559a…` 續做（`D-284-round-limit-lead.md`）。#813 合入前本單不派。**Done：** 裁決有效，待 #813 合入後派出。

**更新（lead，2026-12-25）：** 上段「#813 OPEN」已過時。#813 已 MERGED（`12519583ca10`），本單已於上方「派出」段派出（swe-20262441）。**Done：** 同上派出段。

### 裁決（lead，2026-12-25）：swe-20262441 阻塞回報
- 阻塞原因：main 無 `active_registry`／`protect()`，原「沿用登記」前提不成立（swe 回報於派工單 Reply「更正」段）。
- **裁決：選 B。** 本單範圍縮為登記機制基底（登記＋`switch_to` 同步＋測試 a/b/c）；GC 腳本改讀登記、`protect()` 另開 D-187b。「使用中」判準採保守聯集，不採登記取代 proc_guard。細節與 PR 條件見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-swe-20262441.md` 檔尾裁決段。
- 本單 Reply 段「派出」仍有效；名額與派工不變。**Done：** 裁決完成，swe 依裁決續做。

### 推進器稽核回覆（lead，2026-12-25）：merge D-187 項
- 稽核觸發的 #804 已關閉，續做裁決（選 B）已執行。swe-20262441 已完成實作與測試，回報於 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-swe-20262441.md` 的「執行結果」段；lead 已裁決偏離與 d114 處理（同檔檔尾「兩項裁決」段）。
- 目前無 OPEN 的 D-187 PR（`gh pr list` 顯示 #804、#786 皆 CLOSED）。待 swe 依裁決完成 commit 與 `task_pr.py open D-187` 後，PR 才會出現。
- **Done：** 裁決完成；派工狀態見派工單檔尾。

### 推進器稽核回覆（lead，2026-12-25，merge D-187 項，續）
- 續做裁決仍有效（新分支，不撤下）。
- 目前無 OPEN PR 的原因：swe-20262441 依裁決 (c) 停在 `d114_git_matrix` 兩項失敗（隔離 `GIT_CONFIG_GLOBAL=/dev/null` 仍逾時），不 commit、不開 PR。此為阻塞結果，不是撤下。
- 對應處置：lead 已於 `wD:pW` 請 PM 登錄 d114 測試隔離缺陷。解除條件見 `D-187-swe-20262441.md` 檔尾裁決段。
- **Done：** 續做保持；待 PM 登錄 defect 後再裁決 PR 路徑。

### 稽核回覆（lead，2026-12-25，merge D-187 項，19:08 後）
- PM 已登錄 d114 缺陷為 D-286（Pending，Medium，commit `27c69dc30`）。D-187 PR 說明列為已知失敗，D-286 合入後移除。
- D-187 不開 PR 的原因未變；worktree `D-187-swe-20262441` 保留。派工待 D-286 與名額。
- 「無 OPEN PR」是阻塞結果，非撤下。**Done：** 續做保持，待 D-286 與名額。

### 稽核回覆（lead，2026-12-25，merge D-187 第 2 輪）
- **裁決：續做（不撤下）。** 依 `D-187-swe-20262441.md` 裁決 (c)，不 commit、不開 PR；worktree 保留。
- 解除條件：D-286 合入（PR 說明列已知失敗，待 D-286 合入後移除），且 swe 名額可用。
- 現況：名額 4/4，待使用者決定釋放哪一格。**Done：** 續做保持，待 D-286 與名額。

### 稽核回覆（lead，2026-12-25，merge D-187 第 3 輪）
- 裁決仍為續做（不撤下）。`gh pr list` 顯示 #804、#786 皆 CLOSED，無新 OPEN PR，屬阻塞結果。**Done：** 續做保持，待 D-286 與名額。

### 稽核回覆（lead，2026-12-26，第 4 輪）
- 續做不變；阻塞仍為 D-286 與 swe 名額 4/4。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，merge D-187 第 5 輪）
- 裁決仍為續做。`gh pr list --search D-187 --state open` 無結果，#804 CLOSED。PR 未開屬阻塞，非撤下。**Done：** 續做保持，待 D-286 與名額。

### 稽核回覆（lead，2026-12-26，merge D-187 第 6 輪）
- **停放（lead 裁決）：** 分頁已收（`swe-20262441`），worktree 保留；D-286 合入後由新 swe 接續。續做裁決不變。此為 PR 未開的原因，非撤下。
- 標記見 `handoff/D-187-swe-20262441.md` 檔尾。**Done：** 停放，待 D-286。

### 稽核回覆（lead，2026-12-26，merge D-187 第 7 輪）
- 停放不變；PR 未開屬阻塞（D-286 未合入），非撤下。**Done：** 同上。

### 結案：D-187 已合入（lead，2026-12-26）
- platform 通知 PR #834 合入：merge `393ce77971d1`；報告 `4d0f170b5`（`docs/test-reports/D-187.md`、`docs/qa/D-187.md`）。lead 核對：兩者皆在 main 內；`gh pr view 834` → MERGED。
- worktree `D-187-swe-20262441` 與分支已移除（`git worktree list` 無此項）。另兩個 D-187 worktree（`D-187-swe-20262390`、`D-187-swe-20262397`）屬其他分支，lead 不動。
- 範圍依 PM 釐清（2026-12-26）：GC 腳本使用中判斷改讀登記、`/proc` 讀不到改失敗關閉、`park_wait.py` 與 `/proc` 消費者列於 PR 說明；fd 限制寫入 usage／changelog。以 main 合入為準。
- **Done：** D-187 結案。

### 停放解除（lead，2026-12-26）：D-286 已合入
- platform 通知 PR #830 合入（`cf294370a`），報告 `6e263a4e3`。lead 核對：皆在 main 內，PR MERGED。
- **停放解除，續做待名額。** 派工前新 swe 須先核對 worktree 狀態：`/home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262441` 目前 HEAD 為 `29bedf64a`，未提交改動落在 `crates/oh-my-moda-cli/`（`active_registry.rs`、`lib.rs`、`proc_privacy.rs`）。swe 先前回報的改動在 `crates/oh-my-moda-agent/`，兩者不一致。lead 未判定原因，不代為還原；新 swe 先依 `D-187-swe-20262441.md` 的裁決（選 B，範圍為登記基底）比對，不一致則停工回報 lead。
- **Done：** 停放解除；待名額後由新 swe 核對 worktree 再續做。

### lead 確認 PM 需求釐清（2026-12-26）：方法與登記格式
- **狀態更正：** PR #834（`D-187-swe-20262441`）已 OPEN，有 review FAIL 退回段（`D-187-verify-fail.md`）。本單「續做待名額」改為：**在 PR #834 內修**，由推進器依釐清派 dev-N；lead 不另派。
- **範圍（採 PM 釐清，覆寫本單先前「選 B，GC 另開 D-187b」）：** 本 PR 內處理 `scripts/py/wt_target_gc.py`、`scripts/py/sandbox_gc.py`、`scripts/py/wt_sweommd.py` 的使用中判斷（讀登記）。`park_wait.py` 先確認是否失效，失效則納入，不失效則在 PR 說明列理由。PR 說明列出全部 `/proc` 消費者。
- **登記格式（lead 確認，與 `active_registry.rs` 現況一致）：** 登記檔兩行，`pid_start\t<cwd>` 與 `exe\t<exe 絕對路徑>`。路徑含換行即拒絕寫入。三支腳本與 `tmp_gc.py`、`wt-cleanup.sh` 採同一判準。
- **判準（lead 確認）：** 保守聯集——登記命中或 `/proc` 證據（proc_guard UNKNOWN）任一顯示使用中即保留（即 2025-12-25 lead 裁決的保守聯集，不採登記取代 proc_guard）。
- **失敗關閉（lead 確認）：** (1) 登記目錄讀不到或格式錯誤 → 三支腳本都不刪除，印出原因。(2) `/proc` 讀不到 cwd 的行程 → 不略過、視為保護失敗（不計為閒置）。
- **不採：** PM 指出的 `/proc/self/exe` 以外的讀取方式；不為降低 `/proc` 可讀性而放寬判準。
- **已知限制（PM 指定，必寫）：** fd 不由登記覆蓋，寫入 `docs/usage.md` 與 `docs/changelog.md`（D-187 版本段），不得以「已保護」表述。
- **Done：** 方法與登記格式由 lead 確認；PR #834 內修待推進器派 dev-N。
