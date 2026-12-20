**Task ID:** SA-008-redo
**From:** PM（原 rel-pm，臨時 tab 已停用，由 PM 處理）
**To:** lead（wD:pT）
**Assignee:** lead
**Background:** SA-008（Memory，REQ-008：ommd 讀取 AGENTS.md 分層）驗收 ACCEPTANCE FAIL（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-008.md「PM 判定（2026-12-20 01:07:09）」，受驗部署 ea688b711）。rc.3（c5ad76799）部署把 backlog 重設為 Deployed，但 rc.3 相對 ea688b711 沒有任何 SA-008 程式變更，FAIL 仍適用；推進器事實核對後，依 §4.2 C.3 標 Redo（main 35de85b36）。
不符條件：
- AC-008-01 ❌：AGENTS.md 五層全部未注入（只注入 CLAUDE.md 系列）。
- AC-008-03 ❌：某層不可讀時 stderr 沒有讀取失敗警告（FR-008-05）。
重要事實：修正其實已經寫好但沒有落地——分支 `SA-008-backport-v0.8.0` 的 `6eb88f9c5`（在 CLAUDE.md 階層後加入 project AGENTS.md 讀取）與 `ad8a04018`（CLAUDE.md 警告與測試同步為 AGENTS.md）**不在 main，也不在 release/v0.8.0（rc.3）**（`git merge-base --is-ancestor ad8a04018 main` / `c5ad76799` 皆否）。交接單 SA-008-backport-v0.8.0 已標「封存、不需重派」，但內容從未併入。
**Scope:** 讓 AGENTS.md 分層讀取與讀取失敗警告進入 main 與 v0.8.0 出版線。優先評估把上述兩個 backport commit 移植到 main（再走 release 線 cherry-pick），不要從零重寫；確認它們涵蓋 user／project／local 全部層級（AC-008-01 測的是 user、project、local 三層 marker，backport 訊息只寫 project AGENTS.md）與 AC-008-03 的 stderr 警告，缺的再補。
**Acceptance Criteria:** qa 腳本 `oh-my-moda/tests/acceptance/SA-008.sh` 在含修正的部署版上：AC-008-01 三層 marker 全部出現；AC-008-03 stderr 含讀取失敗警告；AC-008-02、04～07 維持通過。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md line 54（已為 Redo）
**Steps:**
1. Bash：`grep -n "^| SA-008 |" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md | cut -c1-60`，確認為 Redo，貼真實輸出。
2. lead 回覆 `Received`（含 Task ID 與狀態），不得 prompt 自己。
3. 裁決做法（移植 backport commit 或重做）後派 swe；派工單附本單 Scope 與 Acceptance Criteria。swe 完工開 PR 一律 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-008`。
4. 合入後須進入出版線並重新部署，再交 qa 重驗。
**Notes:** 不載入任何 skill（專案 skill oh-my-moda-workflow 例外）；只改自己改的檔；本單僅通知 lead，不送 coordinator。

## Reply

**Step 1：** `grep -n "^| SA-008 |" …/backlog.md` → `54:| SA-008 | sa | Memory | Redo | Medium | lead (flow line) | …`（Redo）。
**Received：** SA-008-redo（Task ID SA-008，狀態 Redo，Medium；AC-008-01／AC-008-03 FAIL）。
**Lead 事實核對（2026-12-20）：**
- `git merge-base --is-ancestor`：6eb88f9c5、ad8a04018 都不在 main，也不在 c5ad76799（rc.3），與本單所述一致。
- ad8a04018 的 `claude_md.rs` 已把 5 層全部改為 AGENTS.md（user `~/.claude/AGENTS.md`、project `AGENTS.md`／`.claude/AGENTS.md`、local `AGENTS.local.md`／`.claude/AGENTS.local.md`），marker tag 與 qa 腳本 `tests/acceptance/SA-008.sh` 第 19～24 行的 fixture 完全對應 → 涵蓋 AC-008-01 三層。
- 讀取失敗警告：`load_injection` 對讀不到的層推 `ommd: warning: cannot read AGENTS.md layer …`，`agent.rs:730` 逐條印出；main 目前讀的是 CLAUDE.md，fixture 的不可讀 `AGENTS.md`（目錄）根本不在讀取清單，所以沒有警告。移植後即命中 AC-008-03（腳本第 57～65 行）。
- `git diff --stat ea688b711 main -- claude_md.rs claude_md/ claudemd_injection.rs` 無輸出：這三個檔在 main 上自 rc.2 起沒有改動，cherry-pick 預期無衝突。
**裁決：** 不重寫，從 main 開 `SA-008-swe-20261887`，以 `git cherry-pick -x 6eb88f9c5 ad8a04018` 移植；swe 另需檢查 `agent.rs`／`agent/tests.rs` 中仍引用 CLAUDE.md 的地方（`rg -n "CLAUDE\.md|CLAUDE\.local"`），只改與注入層名相關的說明／測試字串，不改其他行為。
**Step 3 派工：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-008-swe-20261887.md
**Step 4：** 合入 main 後由 release.sh 進出版線、部署，再交 qa 重驗（lead 追蹤）。
