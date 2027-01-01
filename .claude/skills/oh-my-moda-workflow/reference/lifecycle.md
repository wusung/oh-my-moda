# 從需求到 Done

本檔為開發流程規則正本（原 AGENTS.md Git Worktree §1～5、§3、§4.2）。

## 0. 總覽（原 §3 Standard Workflow）
- **main 主幹**（程式碼＋文件）。出版前先定版號，每個版號在第一個候選版時從 main 切一次 **release 分支**，之後該版號的修正以 cherry-pick 從 main 拉進該分支（branch for release）。版本標記用 semver pre-release：**候選版 `vX.Y.Z-rc.N`**（測試通過、已部署）、**正式版 `vX.Y.Z`**（qa 回歸整版通過，對外版本）。細節見 [release.md](release.md)（原 Git Worktree §6）。
- develop（`/home/ubuntu/Workspace/oh-my-moda-wt/develop`）凍結唯讀：不開分支、不合入。
- dev-N（swe-N）改 code、本機跑 cargo check／test 通過後 commit（2026-12-14），完成後以 `task_pr.py` 開 task PR（一個任務一張 PR，§3.0）；build／test 由 GitHub CI 判定，review PASS 後由 platform 執行 `pr-merge.sh`（腳本內 `gh pr merge`）合併並收尾（使用者 2026-12-12）。batch-merge 批次流程已停用（§3.0.1）。

```mermaid
flowchart LR
  A[swe-N worktree<br/>從 main 開分支<br/>改 code＋commit] -->|task_pr.py open<br/>推分支、開 PR| Q[task PR<br/>TaskID-…→main]
  Q -->|pr_merge.py：merge-guard<br/>task_guard.py| G{merge-guard}
  G -->|FAIL| L1[TaskID-verify-fail.md<br/>swe 在原分支修、重推]
  G -->|CONFLICTING| CF[推 swe tab（無則 lead）<br/>在自己的 worktree 併 main 解衝突、重推]
  CF --> Q
  G -->|通過| RV{review tab<br/>review-start.sh<br/>只讀審查 PR head}
  RV -->|PASS＋auto＋CI 綠<br/>platform 執行 pr-merge.sh<br/>merge commit| M[main 主幹]
  RV -->|PASS＋資源類／策略面| UM[user-merge<br/>使用者在 GitHub 按 Merge] --> M
  RV -->|FAIL 清單／CI FAIL<br/>pr-merge.sh 寫 verify-fail| L1
  RV -->|使用者 Close／Request changes／label<br/>或清單無法採用| PMR[PR-n-review-fail-pm.md<br/>PM 裁決]
  PMR -->|修正：寫 verify-fail| L1
  L1 --> Q
  M -->|本機 main 同步、release.sh<br/>PR-n-done-platform.md| PL[platform 收尾<br/>報告、清理、通知 lead]
  M -->|開放線第一次切 rc：切一次即凍結<br/>只 revert 計畫排除的任務| R[release/vX.Y.Z<br/>build＋test --no-fail-fast]
  M -->|rc.N≥2：屬於本線的修正<br/>cherry-pick -x -m 1| R
  R -->|PASS| C[部署候選版<br/>tag vX.Y.Z-rc.N]
  C -.->|下一個 rc 的基底| R
  R -->|FAIL| T[RELEASE-fail-…-triage.md<br/>卡出版，rel-triage 優先]
  C --> QA{回歸 regress-acceptance.sh<br/>＋本版任務皆已驗收判定<br/>（判定晚於 rc 部署）}
  QA -->|依序，最舊的線先<br/>release.sh --promote| F[同一 commit 打正式版 vX.Y.Z<br/>對外版本；其餘線不重切]
  QA -->|新失敗| T2[REGRESS-…-triage.md<br/>修正後出 rc.N+1]
  F -->|用戶回報缺陷<br/>修正先進 main| HF[hotfix/vX.Y.Z+1<br/>cherry-pick → rc → 正式版]
```

標準流程（編號沿用原 §3）：
0. 使用者依類別直接找角色（roles.md／原 §4.3）：合約／成本／時程 → **PM**；業務需求／操作流程／系統規格／功能行為 → **SA** 寫 REQ → PM 登錄；技術異常／營運問題 → **Lead**（要修時請 PM 登錄 defect）。backlog 只由 PM 登錄（§4.2 A）。
1. **PM** 登錄 backlog（含 Source 欄）、寫 proposal → 交 **Lead**。
2. **Lead** 審設計可行性 → 核准（交 **SWE**）或退回 **PM** 釐清。
3. **SWE** 在自己的 worktree／分支依設計實作。
4. **SWE** commit → `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>`（GitHub 執行）到 QUICK PASS → `task_pr.py open <TaskID>` 推分支、開 task PR（腳本寫 PR 紀錄 `handoff/<TaskID>-merge-platform.md`；不直接 prompt、不直接用 gh）。
5. **task PR 檢查**（§3.0，現行）：推進器規則 10b-pr 背景跑 `pr-merge.sh --check <TaskID>-…`：merge-guard → 衝突退回 swe → review tab → 分級 → CI → `PR APPROVED` 推 platform 執行 `pr-merge.sh <TaskID>-…`（`gh pr merge`）；FAIL → `handoff/<TaskID>-verify-fail.md` → 推進器開 swe 在原分支修。以下批次步驟已停用（§3.0.1，回退用）：**Platform** 跑批次 `handoff/BATCH-<id>-platform.md`：從 main 切、merge-guard＋合併＋build＋test（推批次分支跑 GitHub CI，`ci-result.sh` 判定；CI 不可用才本機）＋驗收（合入前）、`docs/test-reports/<TaskID>.md`＋`docs/qa/<TaskID>.md`；FAIL → `handoff/<TaskID>-verify-fail.md` → 回同一個 dev-N → 下一輪；PASS → `scripts/batch-done.sh <id>` 開 GitHub PR，推進器以 `review-start.sh` 開只讀 **review** tab 審 PR head。
6. 不建立 test-N／qa-N；Lead 只被通知，不是關卡。
7. **review** PASS（或使用者在 GitHub 按 Merge）→ task PR：推進器推 platform 執行 `pr-merge.sh <分支>`，以 `gh pr merge` 合入 main、同步本機 main、觸發 release.sh、寫 `PR-<n>-done-platform.md` 由 platform 收尾（報告、清理、通知 lead）；（回退用批次：）推進器背景重跑 `batch-done.sh` 以 merge commit 合入 main → platform 清理 worktree／分支 → `docs/batches/<id>.md`；review FAIL → 列出的任務寫 verify-fail、批次撤下；使用者退回 → PM 裁決（§3 批次）。
8. **部署**：版本控管已停用（2026-12-25）。推進器規則 1 以 `deploy-ommd.sh --main` 部署最新綠燈 main；不切分支、不打 tag、不建 release（release.md 首節）。
9. **驗收**（§4.2 C）：DEPLOY PASS 後 **qa** 對照 REQ 驗收條件逐條實測，寫 `docs/acceptance/<TaskID>.md`；**PM** 依證據判定，PASS 才標 Done，FAIL 標 Redo 退回 Lead。Lead 不標 Done（DEPLOY PASS 後標 `Deployed`）。
10. **Coordinator** 只管資源、卡住處理與流程腳本；不在需求路徑上（§4.3）。

**退回路徑**：任何角色在驗收條件不符時可退回前一個角色（例：Test → SWE 缺陷、QA → SWE／流程不符、Lead → PM 範圍不符）。具體自動退回見 §4。

## 1. Worktree 與 swe 的工作（原 Git Worktree §1～3）
1. **隔離**：swe-N 一律在自己的 git worktree 工作，**不得修改**主 working tree（`/home/ubuntu/Workspace/oh-my-moda`）、release worktree（`oh-my-moda-wt/release-v*`）與凍結的 develop worktree。**swe 不合併、不跑測試、不寫測試報告與 QA**；main 的程式碼只由 task PR 經 `scripts/pr-merge.sh`（`gh pr merge`）合入（回退用：`scripts/batch-done.sh`）。
2. **開工**（lead）：從 **main** 建 worktree 與分支（命名 `<TaskID>-<label>`），再以該 worktree 為 cwd 開 swe tab：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <TaskID>-<label> /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label> main
   herdr tab create --workspace wD --label <label> --cwd /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label>/oh-my-moda
   herdr pane run <pane_id> moda
   ```
   - 從 develop 開分支 → git-guard 擋。
   - 交接單 `handoff/<TaskID>-swe-N.md`（寫法見 handoff.md），`herdr agent prompt <pane> "請執行 <絕對路徑>"`。
   - swe 的 Received 回覆須附 worktree 路徑與分支名。
   - commit 訊息必含 Task ID（出版與稽核以此辨識任務）。
   - 編輯一律用 worktree 下的絕對路徑（主 tree 程式碼寫入由防護擋下，見 guards.md）。
   - CLI 程式碼在 `oh-my-moda/crates/oh-my-moda-cli/src/main.rs`；`oh-my-moda/main.rs` 不屬任何 crate、不會被編譯（path-typo-guard 擋寫入）。
   - backlog 正本只有 `oh-my-moda/docs/requirements/backlog.md`（根目錄 `docs/requirements/` 被擋）。
3. **swe-N 的工作**：改程式碼（含單元測試程式碼）→ commit 到自己的分支 → `task_pr.py open <TaskID>` 開 task PR（§3.0）。
   - **CI 為最終判定**（使用者 2026-12-10：「全部改為 github action 跑」）：cargo 閘門（`scripts/py/cargo_gate.py`，經 `cargo-limit.sh`）擋 oh-my-moda 主 tree、`ommd-sandbox/` 底下的編譯，以及 `oh-my-moda-wt/` 底下的 build／install／clippy；build、test、clippy 由 GitHub CI 判定，失敗寫 verify-fail 退回修正。
   - **swe 開 PR 前先跑快速測試**（使用者 2026-12-28；取代 2026-12-14 的本機 check／test）：commit 後，改到的每個 crate 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試，貼 QUICK PASS 行，有失敗先修；邊改邊查時的編譯檢查用 `quick_test.py check <crate>`（可未 commit；本機名額有空用本機，滿了改用 GitHub；使用者 2026-12-28）；本機 `cargo check`／`cargo test` 只作 GitHub 連不上時的備援。起因：#113／#119 的 CI 失敗是編譯錯誤（E0063、E0631），本機 check 就能擋下，省掉推送、等 CI、退回的一輪。
   - PR 說明（`--body-file -` 從 stdin 餵；腳本另寫 PR 紀錄 `handoff/<TaskID>-merge-platform.md`），內容：Task ID、分支名、worktree 路徑、原交接單路徑、`git -C <worktree> log --oneline main..HEAD`、改了哪些檔與原因、驗收條件（從交接單複製）。純文件任務加 `**純文件：** 是`（只改 CI／工具設定且混有其他非 crates 改動時可加 `**純設定：** 是`）；crates/ 淨刪 >150 行加 `**大量刪除：** <理由>`（見 §3.0 merge-guard）。
   - **不 prompt platform、不直接用 gh**：`TASKPR OPEN` 後本輪結束：不改分支、不移除 worktree、不刪分支；推進器隨即關 tab（不等 review 結果）。衝突或退回時推進器另開／推 swe 在原分支處理。

## 2. 需求入口與派工前提
見 §5 A／B（原 §4.2 A～B）。lead 只派 backlog 裡存在的任務。

## 3. 批次驗證（原 AGENTS.md Git Worktree §4）
現行流程為 §3.0 task PR；§3.1～3.9 的批次流程已停用、保留作回退（§3.0.1）。

### 3.0 task PR（現行流程，PR-PER-TASK 2026-12-09）
使用者 2026-12-09：「platform 合併工作應該是單純呼 gh merge，而不是自己處理」「先修流程後，再重新用新流程跑」。**一個任務一張 PR，base main**；設計與裁決見 `handoff/PR-PER-TASK-design-lead.md`。
- **swe 開 PR**：commit 後**在任務 worktree 內**執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> --title "<摘要>" --body-file -`（PR 說明從 stdin 餵，內容同舊合併單；不收 `--root`／`--branch`，只操作目前 worktree 的分支；`--body-file` 只收 `-` 或 worktree／scratchpad 內的檔案）。出版線修正分支（`RELEASE-v*`／`REGRESS-*`／`INTEGRATE-*`／`FIX-*`／`DEVELOP-*`，類別 fix）同樣以 task_pr.py 開 fix PR。這五個前綴保留給出版線／main 修正：lead 開一般任務的 Task ID 不得以它們開頭（會被當 fix：merge-guard 加規則 4、不改 `scripts/`、單檔 ≤300 行）。fix 分支比 ID 長時（例：`FIX-x-swe-3` 以 `open FIX-x` 開），退回檔與收尾報告的 ID 取 PR 紀錄 `handoff/<ID>-merge-platform.md` 的檔名（`pr_lib.task_record`／`record_rid` 依「**分支：**」欄由長到短比對分支前綴；2026-12-19 PR #364 退回檔誤寫成 `<分支>-verify-fail.md`，規則 10 未開 swe）。退回檔針對目前 head 時拒絕重推（先修出新 head）；同分支已有別的 ID 的 OPEN task PR 時拒絕（不覆寫）；遠端分支被刪除重建時等舊 PR CLOSED 才開新 PR。腳本推本機 main、以 `OMMD_PR_PUSH=1 push-remote.sh --branch <TaskID>-…` 推分支（gitleaks、遠端非祖先先刪再推）、開或更新 PR（標題 `[<TaskID>] <摘要>`），並寫 PR 紀錄 `handoff/<TaskID>-merge-platform.md`（沿用合併單檔名，推進器狀態機照舊判讀）。agent 不直接執行 gh（git-guard 擋），也不得自設 `OMMD_PR_PUSH`。最後一行 `TASKPR OPEN #<n> <url> <head>`。
- **檢查（`scripts/py/pr_merge.py` 的 task 流程，推進器規則 10b-pr 背景執行）**，依序：
  1. **merge-guard**（`scripts/py/task_guard.py`，合併前檢查，每輪重讀 PR 說明）：crates/ 外不會編譯的 `.rs`、程式碼任務 crates 沒有改動（`**純文件：** 是`／`**純設定：** 是` 豁免；改動全是文件或 CI／工具設定——repo 根目錄或 `oh-my-moda/` 下的 `deny.toml`、`.github/**`、`rustfmt.toml`、`clippy.toml`、`.cargo/config*`、`rust-toolchain*`——且至少一個設定檔，不需標記，2026-12-20 #460；只改文件仍須標記）、crates 淨刪除 >150 行且刪多於增時 PR 說明須有 `**大量刪除：** <理由>`、新增 bash 邏輯（bash_lint）。放在合併前檢查而不放 CI workflow：例外標記寫在 PR 說明，改說明不會重跑 CI；失敗要寫 verify-fail 交 swe，和 review FAIL 走同一條退回路徑。FAIL → `handoff/<ID>-verify-fail.md`（實作缺陷）＋label `merge-fail`（與 review／CI 的 `review-fail` 分開）＋留言。fix 分支另加規則 4：不改 `.github/`、`scripts/`，非新增檔單檔變動 ≤300 行。PASS 依 head＋PR 說明 crc 快取。
  2. **衝突**：GitHub `mergeable=CONFLICTING` → `PR WAIT … conflict`。推進器推該任務的 swe tab，請它在自己的 worktree 執行 `git merge main`（不 rebase、不 force）、解衝突、commit，再以 task_pr.py 重推（推最新派工單指向該分支的 swe tab）；沒有這樣的 tab → 在 verify-fail 追加衝突退回段（`**退回原因：** 衝突`，實作缺陷，同一 head 一次；寫單前重查 GitHub，head 已變或已可合併就不寫），規則 10 以 swe-fix-start.sh 開 swe，swe_facts 判 conflict 階段。腳本與 platform **不代解衝突**。
  3. **review**：沿用審查分頁（`review-start.sh <TaskID>-… <n> <head>`；同一 PR head 一個分頁，分頁數受 `REVIEW_CAP` 限制〔預設 3〕，判定保存同 pr/*）；FAIL 清單格式同批次（`- <TaskID>｜實作缺陷|需求待釐清｜<理由>`）→ verify-fail；使用者退回（Close、此 head 上的 Request changes、使用者加的 label review-fail）或清單無法採用 → `PR-<n>-review-fail-pm.md` 交 PM（依 head 續寫一段、重新通知；PM 在 Reply 寫 `**放行：** <head>` → 此 head 不再因上述訊號退回，`**裁決完成：** <head> <日期>` → 停止通知）。**無判定時 CI 已紅先退回**（2026-12-18 #307：head 的 CI lint／windows-build 已失敗，仍在單一 review tab 佇列等 70 分鐘以上）：此 head 的 CI 已跑完且失敗（run commit＝PR head）、與 main 的失敗不同 → 不等 review，直接走第 4 步的 `CI FAIL（run <id>）` 退回（同一條 verify-fail／label／留言路徑）；CI 未完成或與 main 相同 → 照舊純 `PR WAIT`（review 與 CI 並行）。
  4. **CI**（先於分級，2026-12-11：紅燈的 PR 不交使用者合併）：`ci-result.sh --pr <n> --require scripts-e2e,lint` 對 merge-base 基準為 PASS／NOREGRESS，且 run commit＝PR head；FAIL → verify-fail（`CI FAIL（run <id>）`，每輪重查，同一 head 重跑 CI 通過即恢復）。**main 壞了不是 PR 的錯**（2026-12-16 事故：main lint 壞掉，所有 PR 被退回）：失敗與 main 自己的失敗相同（見 §3.11）→ `PR WAIT … CI 失敗與 main 相同（main <sha12> 壞了…）`，不寫 verify-fail；main 修好後照舊退回，verify-fail 附「併最新 main 重推觸發新 CI」提示。
  4a. **暫緩合併**（2026-12-23 PR-HOLD：任務已完成，但依 PM 裁決須等別的條件成立才能合入，例：SA-210 等 v0.10.0 backport）：PR 紀錄 `handoff/<ID>-merge-platform.md` 有一行 `**暫緩合併：** <理由與解除條件>` → 第 1～4 步照常（merge-guard、衝突、review、CI 的退回不受影響），通過後回 `PR WAIT #<n> <url> <head> 暫緩合併（<理由>；…）`，不分級、不回 `PR APPROVED`，推進器不推 platform 合併、work_audit 判 QUEUED 不催；swe_facts 判 wait（附理由），推進器規則 2 照常關 swe tab、釋放名額。**寫入**：PM 裁決（或 lead 依裁決）以 Edit 在 PR 紀錄檔尾加該行；PR 還沒開時，請 swe 照常以 task_pr.py 開 PR 後再寫（task_pr.py 重推時保留屬本分支紀錄的這一行，swe 不得自行移除）。退回後才寫入或移除該行（PR 紀錄比 verify-fail 新）不影響派修：verify-fail 最後退回的 head＝紀錄 `**Head：**` 且非「只改說明已修好」→ `merge_facts` 仍判 fail、swe_facts 仍判 fix／conflict（`scripts/py/merge_record.py refail`，2026-12-23 PR #651 審查）。**移除**：解除條件成立時由寫入者刪除該行，下一輪推進器照常 `--check` → `PR APPROVED` → 合併；沒有該行的 PR 行為不變。單一 PR 用本行；整批暫停用 `hold-batch`、全出版暫停用 `release/hold`。
  5. **分級**：`pr_policy.py --kind task|fix`（使用者 2026-12-12 「讓 platform 合併吧！ 開放自動合併。 只有遇到資源類/策略面才需要由我處理」，取代 2026-12-10 A1 白名單）：只有資源類／策略面（§3.6「合併分級」清單）與 basename `next.md`／`changelog.md`（出版文件只由 PM 寫）是 user-merge（只審不合，等使用者在 GitHub 按 Merge），其他 auto。
  5a. **合併結果編譯檢查（同一時間只有一支 Rust PR 持有檢查，其他 Rust PR 等它，上限 30 分鐘；D-447 單一持有者釋放：2027-01-01）**（`scripts/py/merge_check.py`，2026-12-31；起因：PR #1059、#1060 各自 CI 通過、合在一起編譯失敗）：PR diff 含 `*.rs` 或 `Cargo.toml`，且該 head 的 CI run 建立之後 main 又合入改到這類檔案的 commit → 回 `PR APPROVED`／合併前先觸發 `.github/workflows/merge-check.yml`（checkout main、合併 head、`cargo check --workspace --tests`），回 `PR WAIT`，後續輪次查結果；`--status` 只讀不觸發。名額釋放：檢查通過（result="pass"）但結果已不可沿用（main 之後有新 Rust 改動）、已超過 HOLD、已併入 main（head 是 main 的祖先）、或紀錄不再為 pass（fail/giveup/已移除）→ 立即釋放名額，其他 Rust PR 立即取得，不等 HOLD。通過後 main 沒有再合入 Rust 改動就沿用結果，有就重新檢查。衝突或編譯錯誤 → verify-fail（`合併結果編譯 FAIL`，swe 併入最新 main、修正後以 task_pr.py 重推）；main 本身編譯失敗、或 main CI 尚未測到該 main commit → `PR WAIT`，不退回。runner／網路失敗 → `PR WAIT` 並重觸發，最多 2 次；仍失敗開 `handoff/PR-<n>-merge-check-<head12>-triage.md`，不放行。限制：只擋編譯失敗（合併後的測試失敗仍由 main CI 發現）；使用者在 GitHub 自行合併的 PR 不經過此檢查。
  6. **合併**：`--check` 回 `PR APPROVED` → 推進器推 platform（本輪全部 APPROVED 合成一則，key `pr-merge-batch-<sha12>`，同一清單 600 秒一次；依序擋出版的先、同級依編號；已合入的 head 不列，automation.md 10b-pr）逐張執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-merge.sh <分支>`；腳本內再驗全部閘門後執行 `gh pr merge --merge --match-head-commit <head> --subject "Merge pull request #<n> from <owner>/<分支>"`（lib-release.sh `batch_merges` 依此辨識任務）。
- **合入後**（與批次 batch-done.sh 合入後等價；使用者在 GitHub 按 Merge 的 task PR 由 worker 掃 7 天內已合併、未收尾者補做，冪等）：驗 merge commit（≥2 親代、含 head）→ 刪遠端分支 → 本機 main 同步（`pr_lib.sync_main`，持 `.pr-land.lock`）→ `release.sh --dry-check`，WOULD-RUN 就背景出版 → 寫 `handoff/PR-<n>-done-platform.md` 推 platform 收尾（CI 結果、測試報告／QA、usage 教學、清理 worktree／分支、通知 lead）。合入與收尾只放行 platform tab 的 pane（`pr_lib.platform_pane`：`HERDR_PANE_ID` 所在 tab 的 label＝platform）與推進器背景程序；其他 agent 工作階段或 herdr pane 內執行 → WAIT。合入後 main 的 CI 轉紅（相對合併前基準是新失敗）→ `handoff/MAIN-CI-fail-<sha12>-triage.md`，不自動 revert。驗收（§5 C）、QA 抽審照舊。
- 退回後：推進器規則 10 依 verify-fail 以 `swe-fix-start.sh` 開 swe 在原分支修，重推後同一張 PR 更新、重新 review。
- 輪數上限（2026-12-10，參考 issue-herdr；2026-12-16 改自動續做；2026-12-16 裁決綁 head）：同一張 PR 已退回 `pr_lib.ROUND_MAX`（3）個其他 head，再次退回（merge-guard／CI／review／衝突）時寫 `handoff/<ID>-round-limit-lead.md` 知會 lead，但**自動續做**：照常追加 verify-fail、推進器規則 10 照常開 swe（起因：18 張輪數上限單 lead 有 16 張裁決續做，每張等 4～16 小時、swe 名額空著）。每次升級（同一 head 一次）在單的**檔尾**追加 `## 退回第 N 次（head <40 位>）` 段（段內 `**來源：** … PR #<n> 第 N 次退回：…`；自動續做段寫 `**自動續做：**`）。達 2×ROUND_MAX 個其他 head → 不追加 verify-fail、不再開 swe，段內寫 `**已達輪數上限 L：**` 與 `**lead 要寫：**`，交 lead 裁決。**裁決只認綁 head 的行**：在該段之後另起一行 `**裁決：** <該段 head 40 位> 續做|作廢|排除 <理由>`（比照 `PR-<n>-review-fail-pm.md` 的 `**放行：** <head>`）；不帶 head 的「續做」、寫在該段之前或寫給其他 head／其他 PR 的裁決、Reply 的 `**裁決完成**` 都不算——沒有有效裁決 → 上限不變、不開 swe-fix，work_audit 依既有冷卻推 lead（NEXT `pr-round-limit`）。（起因：2026-12-16 PR #186／#184／#150 一天各退回 5～7 次、都 CONFLICTING；round-limit 單一個 Task ID 共用一個檔，lead 對舊 PR #114、#65／#86 的「續做」與「本輪處理結果」重申的續做被當成新裁決，上限一再提高、swe-fix 空轉。）有效「續做」→ 從該段停下處再給 ROUND_MAX 輪，同一個停下的 head 在下一輪評估時追加 verify-fail（一次），規則 10 開 swe，lead 不必另派。**同一張 PR 續做最多有效 `pr_lib.ROUND_CONT_MAX`（2）次**：之後的停下段只收作廢／排除（第三次續做不生效、仍等 lead），要再試 → lead 以 pr_close.py 關 PR、從最新 main 開新分支重派（新 PR 重新計數）。有效「作廢／排除」→ 該 PR 從 ROUND_MAX 起一律停下，lead 以 `scripts/py/pr_close.py <n> --reason "<裁決理由>"` 關閉 PR（不交使用者），或排除、拆小或補需求後重派。2026-12-16 前的舊格式（`## 再次退回` 段、Reply 內不帶 head 的續做）不計：舊單一律視為無裁決，自動續做到 2×ROUND_MAX、之後在檔尾補新格式段等 lead。判定 `pr_lib.round_sections`／`round_verdict`／`round_state`；work_audit.py 把狀態含「輪數上限：交 lead」的 PR 歸 lead（NEXT `pr-round-limit`），名額滿時只有 `pr_lib.round_continued`（最新停下段已有效續做）才排隊；lead_nudge.py 只列停下等 lead 的單（`pr_lib.round_waiting`），自動續做中與已有效裁決的不列。
- **關閉 task PR 由 agent 執行，不交使用者**（使用者 2026-12-13：「非資源/決策的 PR ，自動請 sa/pm/lead 安排人員關。不要再我手動關」）：非資源／決策的 task PR（被同一 Task ID 的新 PR 取代、lead 裁決作廢／排除／無程式碼可修）一律以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py <n> --reason "<理由>" [--superseded-by <新 PR#>]` 關閉：lead 負責（被取代、輪數上限、作廢裁決）；pm 在 PR review-fail 撤下流程（`PR-<n>-review-fail-pm.md` 裁決撤下）時執行；sa 經 lead 安排執行。腳本只關本 repo 帳號、非 fork、base main 的 OPEN task／fix PR（batch-*、pr/* 拒絕），不刪分支，留言註明理由與取代 PR。被取代判定：work_audit.py 發現同一 Task ID 有編號較大的 OPEN task PR → 舊 PR 歸 lead（NEXT `pr-superseded`）。使用者只處理敏感路徑的合併（user-merge）與資源／決策事項。agent 仍不得直接執行 `gh pr close`（git-guard gh 白名單，guards.md）。關閉後的 backlog 狀態、後續單與 PR 紀錄封存依 roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表（2026-12-14）。
- 積存合併單：上線時由 coordinator 執行 `scripts/py/migrate_merge_tickets.py`（預設 dry-run；`--apply` 對有效單推分支開 task PR，有進行中批次時拒絕；backlog 已 Done 不轉；淨只有刪除或 task_guard FAIL 判「待裁決」；不存在／已合入／無法轉換／待裁決彙整到 `handoff/MIGRATE-<日期>-lead.md` 交 lead；同分支已有 PR 紀錄的舊單判「重複」，不覆寫已開的 PR；合併單只列出、不刪）。

### 3.0.1 batch-merge 批次流程（已停用，回退用）
- **batch-merge 批次流程已停用**（PR-PER-TASK 2026-12-09）。`docs/coordination/.pump/hold-batch` **保留**作為回退手段：存在時推進器不開新批次；刪除即回到下列 §3.1～3.9 的批次流程（屆時 task PR 紀錄也會被當成合併單收進批次，回退前先關閉開著的 task PR）。
- 以下 §3.1～3.9 只在回退時適用。

### 3.1 開一輪（推進器規則 10）
- 條件：「沒有進行中的批次」且「有待驗證的合併單」，且以下**任一**成立：①最舊一張已等 10 分鐘（`BATCH_WAIT`）；②目前沒有 dev-N 在工作。
- 寫 `handoff/BATCH-<id>-platform.md` 並推 platform。一次只有一輪。

### 3.2 合併只由腳本做
- 決定：使用者 2026-12-08。起因：批次 20261207-1854 platform 手動合併 14 小時——自寫程式碼 commit、手動解衝突、合併訊息不合規。
- 指令（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-merge.sh …`）：
  - 合併前：`batch-merge.sh <id> --empty`（批次 worktree 設為 main；基準失敗由 CI 取得，本機不跑基準測試，見 §3.4）。
  - 合併：`batch-merge.sh <id>`。
  - 排除失敗任務重建：`batch-merge.sh <id> --exclude <TaskID…>`（重設回 main、保留 `target/` 編譯快取）。
- 腳本依批次單表格：只認第一個 `| Task ID |` 表格；修正分支 `DEVELOP-REGRESS-*`／`REGRESS-*`／`RELEASE-v*`／`INTEGRATE-*` 先合；同一分支或 Task ID 只合一次；Task ID、分支名、合併單路徑不合格式即 FAIL。分支須為 `<TaskID>`、`<TaskID>-…`，或出版線修正的 forward-merge 分支 `RELEASE-v<X.Y.Z>-<slug>`（任何 Task ID 都可配；與 release.sh 的線歸屬一致，lib-batch.sh `batch_branch_of`；使用者 2026-12-09，見 release.md「候選版」第 4 點）。
- 逐一跑 `merge-guard.sh`（最後一行 `GUARD FAIL` 就不合併）。擋：
  - 實作寫在 crates/ 外不會被編譯的 `.rs`；
  - 程式碼任務 crates/ 無改動（合併單 `**純文件：** 是` 例外）；
  - crates/ 淨刪除超過 150 行（合併單 `**大量刪除：** <理由>` 例外）；
  - 出版線修正分支（`RELEASE-v*`、`*-backport-v*`）改到 `.github/`、`scripts/`，或非新增檔單檔增刪超過 `GUARD_FIX_MAX_LINES`（預設 300；rustfmt 式整檔格式化）→ 拆單（2026-12-09；backport 分支另由 `backport-register.sh --seal` 擋）。
- 通過 guard → 以標準訊息 `git merge --no-ff --no-edit` 合併。
- 結果處理：
  - merge-guard FAIL 或衝突 → `merge --abort`、寫／追加 `<TaskID>-verify-fail.md`（`**分類：** 實作缺陷`）、跳過。
  - 分支已在 main → SKIP。
  - 非衝突的合併錯誤 → 停止（`BATCH-MERGE FAIL`），交 triage `BATCH-<id>-merge-fail-triage.md`，不寫 verify-fail。
- platform 不得自己 `git merge`、解衝突、改合併訊息或在批次分支 commit 程式碼。防護層：
  - git hook `commit-msg` 在 `batch-*` 分支只放行腳本的合併（`OMMD_BATCH_MERGE=1`；git-guard 擋 agent 自設，也擋 `commit -n`、`commit-tree`）與只改測試報告／QA／批次報告／`usage.md` 的 commit（白名單在 `scripts/lib-batch.sh`）。
  - hook 擋不到 cherry-pick、rebase、fast-forward；**最後一道是 batch-done.sh 開 PR 前的歷史檢查**：每個合併訊息須為標準格式、內容須等於兩個父的乾淨合併（`git merge-tree`）、來源分支須在批次單表格且只合一次；一般 commit 只能改報告。不合規 → `BATCH-DONE FAIL`。
- 測試一律 `cargo test --workspace --no-fail-fast`（不加時第一個失敗的 crate 就停，後面 crate 的失敗被遮住）。CI 的 build-test job（2026-12-09 起）以 `cargo nextest run --workspace --no-fail-fast`＋`cargo test --workspace --doc --no-fail-fast` 跑，失敗鍵格式與本機 cargo test 相同（ci-result.sh 對應 nextest binary-id）；只改文件（handoff／docs／tasks／*.md）的 push，build-test 以略過步驟結束、ci-result.sh 判 PASS／NOREGRESS（`SKIPPED` 行；沒有 `ommd-bin`，`BIN FAIL`）。
- CI 的 `repeat-d197` job（手動觸發，2026-12-25 加入）：只認 `workflow_dispatch`，其他事件 skipped。建置與快取同 build-test（shared-key `build-test`、`save-if: false`），以 `cargo test --test it <名>::` 並行 7 個行程（`sa201_paste_collapse sa154_interactive_rendering d023_interactive_tool_rendering d064_default_model sa096_statusline sa202_interactive_tools sa074_run_loop`），每行程連跑 20 輪，每輪等全部結束；任一次失敗 job 即 FAIL，逐輪印結果與失敗輸出。不在 ci-result.sh 判定內；D-197 條件 2 證據＝該手動 run 的 URL 與結果。觸發與合併由使用者在 GitHub 執行。

### 3.3 批次逾時與撤下
- 條件：批次分支存在且尚未開 PR（`PR NONE`），自批次 id 時間起算超過 3 小時（`BATCH_MAX`）。
- 動作：推進器中斷 platform（批次 worktree 有 cargo 在跑、或 platform 正以 `ci-result.sh --sha batch-<id>` 等 CI 時延後，最多再 1 小時），寫 `BATCH-<id>-timeout-triage.md` 交 triage。等 review、PR 合併後的收尾不算逾時。純時間型規則，推進器 600 秒定時觸發。
- triage 續做，或 `batch-abandon.sh <id> --reason "<原因>"` 撤下：
  - 冪等：沒有 PR 也可。
  - 「已合入」以 main 歷史上有沒有該批次的合併判斷。
  - 報告已在 main 時只清殘留分支／worktree；PR 仍開著則不清、交 triage。
- 巡邏以 `batch-abandon.sh --cleanup-only` 自動清殘留；沒有報告也沒有批次單且超過 24 小時的批次分支只告警 triage。

### 3.4 合入 main 前擋下失敗（build／test／lint／scripts-e2e 以 GitHub CI 判定）
- 決定：coordinator 2026-12-08；使用者裁決「採用提早推送」（批次合併後推 `batch-<id>` 跑 CI；重建後先刪遠端再推，2026-12-08 P2 方案 b）。PR 在測試**之後**才由 batch-done.sh 開，順序不能直接看 PR 的 CI；最小改動＝合併後先以 push-remote.sh 既有的 `--branch batch-<id>` 模式推批次分支（`.github/workflows/ci.yml` 的 push 觸發含 `batch-*`），不開 PR、不動 main，「PR 合併才進 main」不變。
1. `batch-merge.sh <id> --empty` → `batch-merge.sh <id>` 合併。
2. 每次合併或重建後推一次：`push-remote.sh --branch batch-<id> --quiet`（gitleaks 後推送；最後一行 `PUSH OK`；`--quiet` 失敗只回報不通知 triage，gitleaks 發現除外）。遠端批次分支不是本機分支的祖先（§3.5 重建後）時，腳本先以 `gh api DELETE` 刪遠端 `refs/heads/batch-<id>` 再一般推送，不 force（使用者 2026-12-08 裁決 P2 方案 b）。同一先刪再推規則只用於 `batch-*` 與 release.sh 推的 `release/v<X.Y.Z>`／`hotfix/v<X.Y.Z>`（使用者 2026-12-08 裁決「release／hotfix 分支先刪遠端再推」，release.md「候選版」第 3 點）；其他分支一律拒絕。
3. `ci-result.sh --sha batch-<id> --baseline $(git merge-base main batch-<id>) --timeout 540 --download-bin ~/.cache/oh-my-moda/ci-bin/batch-<id>`（每次最多 9 分鐘，`CI PENDING` 就重跑，累計上限 120 分鐘）：
   - **基準**＝main 的 push run 中，headSha 是批次 merge-base 祖先（或本身）的最新一個；它還沒跑完就等，不退回更舊（cancelled／沒有 build-test 結果才往更舊找）。往回最多 10 頁×100 個 run（`scripts/py/ci_baseline.py`；與較舊 run 之間只改文件的 run 不查 jobs）；仍找不到 → `CI ERROR 無基準：…`＝merge-base 太舊，分支合入最新 main 後重跑（不是暫時性錯誤）。`BASEFAIL` 行＝**基準失敗**（不算本批任務）。
   - 失敗測試鍵＝`<測試執行檔>::<測試名>`（整合測試執行檔 `it` 的鍵為 `<檔名>::<測試名>`；doctest `<crate>-doc::<名稱>`），跨 crate 同名測試不會互相抵銷。
   - `CI NOREGRESS` → 通過；`CI NEWFAIL <n> <鍵…>`、`CI FAIL <run> build`、`CI FAIL <run> abort=<目標>`（測試執行檔被訊號／exit 中止，其他失敗可能被遮蔽，不比對基準）、`CI FAIL <run> job=lint|scripts-e2e`（`--require` 預設兩者；skipped 不算失敗）→ §3.5。
   - 同 commit 多個 run：任一 run 的結果可判定即判定；只認本 repo 的 run（fork 同 sha 不等）；queued 超過 30 分鐘標 STALE 略過。
   - **沒有 CI 結果**（推送不是 `PUSH OK`、`CI ERROR`、`CI PENDING 無 run`／`只有 STALE run` 超過 15 分鐘、累計逾時）：本機不編譯（使用者 2026-12-10：「所有需要 build 都用 github action 處理」），本批不合入 main，寫 `handoff/BATCH-<id>-ci-unavailable-triage.md`（附推送與 ci-result 最後一行）交 triage；批次報告註明原因。
4. 逐項驗收：要執行檔時用步驟 3 的 `BIN OK <路徑>`（CI 的 `ommd-bin` artifact，保留 3 天）；`BIN FAIL` → 重跑步驟 3 取執行檔，仍失敗依「沒有 CI 結果」處理（本機不編譯）。此時尚未合入 main。成功的部分部署，失敗的退回。
- §3.5 排除重建後：重跑步驟 2～3（推送會先刪遠端舊分支，見上）、等 CI 判定，再做步驟 4；沒有 CI 結果的處理相同。PR 開出後 GitHub 對最終內容再跑一次 CI（`ci-result.sh --pr <n> --baseline main --timeout 0` 可查，資訊用，不擋合併）。
- 全部任務失敗、不開 PR 的批次：報告 commit 後巡邏的 `batch-abandon.sh --cleanup-only` 連同遠端批次分支一起刪（沒有開著的 PR 才刪）。
- 批次等 CI 期間（`ci-result.sh --sha batch-<id>` 執行中）推進器規則 10 的逾時比照 cargo 在跑：最多再延 1 小時（§3.3）。
- concurrency：main 上執行中的 run 不取消，但同 group 只保留一個 pending（較舊的 pending 仍會被取代）；基準採「merge-base 祖先中最新有結果的 run」，不依賴逐 commit 的 run。

### 3.5 沒過 → 排除並退回
- build 失敗、基準以外的新失敗測試、驗收不符 → 判斷肇事任務，寫 `handoff/<TaskID>-verify-fail.md`（失敗項目、真實輸出、建議修正點、`**分類：** 實作缺陷|需求待釐清`）。
- 推進器以 `swe-fix-start.sh` 開新 dev-N 在**同一分支**修，下一輪批次再驗。
- platform 刪掉批次分支、**排除這些任務重建批次**，重跑直到剩下的都通過。
- 無法歸因 → `handoff/BATCH-<id>-test-fail-triage.md` 交 triage，本批不合入。

### 3.6 通過 → 開 PR、review、合入 main
1. 寫 `/home/ubuntu/Workspace/oh-my-moda-wt/batch-<id>/docs/test-reports/<TaskID>.md` 與 `…/batch-<id>/docs/qa/<TaskID>.md`（批次 worktree 根目錄的外層 docs/；內層 `oh-my-moda/docs/` 禁止新增），commit 到批次分支。
2. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/batch-done.sh <id>`：
   - 檢查批次切出後 main 的程式碼沒變（變了 → FAIL、重建批次）；
   - 把 main 的新文件 commit 合入批次分支；
   - **開 GitHub PR，review 通過才合入**（`scripts/pr-merge.sh`：先推 main、gitleaks 後推批次分支、`gh pr create`）；batch-done 回 `WAIT` 等 review，platform 本輪停在這步。
- **PR 挑選**：同名批次分支有多個 PR 時只認 head 是本機批次 commit 祖先的 PR（OPEN 優先）。批次重建後的過期 OPEN PR 自動留言關閉；開新 PR 前，遠端批次分支若不屬於本機批次就先刪除。過期 PR 已在 GitHub 合併 → `PR FAIL`（持續性）交 triage 上報使用者裁決。
- **作者、審查者、合併者**（使用者 2026-12-09；2026-12-12 「讓 platform 合併吧！ 開放自動合併。 只有遇到資源類/策略面才需要由我處理」）：作者（swe 的 task／fix、platform 批次、coordinator 的 `pr/*`）開 PR；review tab 判定；合併者＝platform：推進器在 `PR APPROVED` 時推 platform 執行 `scripts/pr-merge.sh <分支>`，所有閘門（merge-guard、衝突、review 判定、CI、分級）都在腳本內，platform 不得直接 `gh pr merge`。其他 agent 不得執行 pr-merge.sh 的合併形式（git-guard）。碰資源類／策略面的 PR 只審不合，由使用者在 GitHub 按 Merge。批次 PR（回退用）仍由推進器背景 batch-done.sh 合併。
- **review agent**（推進器規則 10b）：PR 等 review 且目前 PR head 沒有成立的判定時，以 `scripts/review-start.sh <batch id|pr/<slug>> <PR 編號> <PR head>`（實作 `scripts/py/review_start.py`）開非常駐 `review` tab（批次 PR 與 `pr/*` PR 共用；同時最多 `REVIEW_CAP` 個分頁〔預設 3，`scripts/py/review_slots.py`〕，每個 PR head 至多一個分頁；批次優先、批次占一個名額，見 §3.10）：
  - 先在鎖內預留分頁紀錄 `docs/coordination/.review-started`（**多分頁：一行一個分頁**，`<PR 編號> <head> <pane|-> <epoch> <批次 id 或 pr/<slug>> <token>`；鎖 `.review-started.lock`〔flock〕；pane `-`＝建立中，300 秒未續約即視為失效，建置中由 `keep_alive` 每 60 秒續約（上限 1800 秒）；建 tab 後換成實際 pane；建 tab 失敗 → 移除該行）。**同一 PR 編號一次只一個分頁**（2026-12-25）：已有其他 head 的未結分頁 → 預留回 `pr_busy`，新 head 等舊分頁關閉（10c）後才開，因為審查目錄 `docs/coordination/.review/PR-<n>/` 與單 `handoff/PR-<n>-review.md` 以 PR 編號為鍵，兩個 head 同時審會互相覆寫。**token 規則**：每筆預留帶隨機 token（`t`＋16 hex，reserve 時產生，經 `--tok=` 傳給 review-start.sh）；bind、續約、移除只改 token 相符的那一筆，不改同 (PR, head) 的其他紀錄；token 紀錄已失效 → bind 失敗 → 關閉剛建的 tab、不補寫、未開審查（fail closed）。讀不到或格式不符 → 不開新分頁（fail closed）；舊的單行格式即合法的一筆，不需遷移；
  - 審查資料（改動檔案、自動檢查含敏感路徑分級、各任務完整 diff；`pr/*` 為 PR 完整 diff `PR.diff`）產生到 `docs/coordination/.review/PR-<n>/` 並以該目錄為 cwd；重產交接單 `handoff/PR-<n>-review.md`。
  - 啟動：`env OMMD_AGENT_ROLE=review CLAUDE_MODA_MODEL=<審查模型> moda --setting-sources user --permission-mode dontAsk --settings <審查目錄>/review-settings.json --model <審查模型> --disallowedTools Bash,…`（審查模型預設 nim/nemotron-3.5-super-120b，`OMMD_REVIEW_MODEL` 覆寫，2026-12-27）；沒有 Bash，只能 Read／Grep／Glob 與 Edit 本 PR 的 review 單；未允許的工具直接拒絕、不跳詢問（2026-12-18）。卡住（blocked ≥10 分或開工 ≥45 分無判定）由推進器規則 10c 回收（automation.md）。
  - 模型順序（2026-12-31）：`OMMD_REVIEW_MODEL` → `~/.local/state/oh-my-moda/agent-model` 內的 `claude-*`（走 Claude，不帶 `CLAUDE_MODA_MODEL`）→ 預設 NIM。移除旗標檔即回到 NIM。
  - review 只寫開工紀錄那個 PR 的 review 單；其他角色一律不得寫 review 單。path-typo-guard 擋非 review 角色以 shell 寫入；Edit／Write 不再攔（edit-guard 2026-12-10 移除，使用者：「完全回到 Claude Code 預設」），review tab 的寫入範圍只靠工具組與提示約束。
  - 判定格式：Reply 區 `**Head：** <PR head 40 位>`，下一行 `**Review：** PASS|FAIL`（解析時中間只容許空行，2026-12-11）；FAIL 另列 `- <TaskID>｜實作缺陷|需求待釐清｜<理由>`。判定標準與備註區見 roles.md review 節（2026-12-25）：備註寫在 Reply 最後（`**備註：**` 起算），不影響判定。
  - 判定只在**全部**成立時採用：開工紀錄的 PR 與 head 相符、review 單比開工紀錄新、Reply 區（``` 區塊與 > 引用以外）Head 與 Review 各恰好一行且相鄰；否則視同沒有判定。
  - **判定保存**：判定成立時 pr-merge.sh（`--status` 除外）寫 `docs/coordination/.pump/review-verdict-<n>-<head 前 12 位>`（內容 `PASS|FAIL <head>`）；分頁紀錄移除前（關 tab、pane 已不在、預留逾時）也先保存該 PR head 的判定。review 單的判定不成立時改讀保存檔（head 須相符），所以下一個 review 開工不會讓前一個 PR 的 PASS 失效；review-start.sh 對已有判定（含保存檔）的 head 不再開 review；PR 合併或關閉時隨狀態檔清除。推進器規則 11 只提交與開工紀錄相符、或單內 Head 與判定都與保存檔相符（快速路徑關 tab 後立即開下一張、開工紀錄已覆寫，2026-12-23 PR #657 review）的 `handoff/PR-<n>-review.md`（`pr_lib.py handoff-filter`），其他 review 單不自動 commit。
  - **併 main 後沿用 PASS**（PROC-review-reuse-pump-speed 第 1 節，2026-12-24；實作 `scripts/py/review_reuse.py`，`review_start.py` 在建 review tab 之前呼叫；**批次（kind batch）一律不沿用**，PR-793 review：批次 PASS 覆蓋多任務逐任務 diff，沿用等效未定義）：新 head 相對判定的 head（review 單第一個 `**Head：**`，且該判定已成立）只多「併入 origin/main」的合併 commit 時，沿用 PASS、不開 review tab。全部成立才沿用，任一不成立或查詢失敗即重審（fail closed）：①判定為 PASS（FAIL 不沿用）；②舊 head 是新 head 的祖先，舊..新之間（不含已在 origin/main 上的 commit）每個都是合併 commit、恰有一個親代在 origin/main 上（沒有自寫 commit）；③每個合併的 tree 等於以同樣兩親代重算的 `git merge-tree --write-tree` 結果（解衝突或人工改動 → 重審）；④原判定 Reply 不含附帶條件（「附帶」「合併前」「須處理」「待處理」「需先」「前提」）。沿用時：review 單末尾追加「**沿用判定：**」行（舊 head、新 head、理由）、判定保存為新 head 的 PASS、patrol.log 記 `沿用 PR #<n> 的 PASS`。CI 仍在新 head 上跑並須通過（pr-merge.sh --check 照判）；敏感路徑由使用者合併的規則不變。
  - review tab 不需回報 AGENTS.md hash（非常駐工具角色，§8.1 例外）；不重啟（判定後關 tab，需要時重開）。
- **合併分級**（`scripts/py/pr_policy.py`，user-merge 清單的正本，本文件不重抄；所有類別同一份，使用者 2026-12-12 收斂為資源類／策略面）：**2026-12-16 再收斂**（使用者：「可以改善讓流程自動處理通過嗎？」）：coordinator 的 pr/* 改 `.github/**`、`scripts/hooks/**`、`scripts/git-hooks/**`、`pr_policy.py` → review agent PASS＋CI 通過即由流程自動合併；task／fix 碰到仍 user-merge（swe 不得改防護）；`.claude/settings*.json`（權限）、資源上限、AGENTS.md／CLAUDE.md、憑證檔名（task／fix 的 *.rs 除外）、符號連結、git 屬性仍 user-merge。PR diff（`merge-base(origin/main, head)..head`，`--no-renames`）碰到防護／權限／CI 策略（`.github/**`、`scripts/hooks/**`、`scripts/git-hooks/**`、任何層級的 `.claude/settings*.json`）、合併策略本身（`scripts/py/pr_policy.py`）、產品原則／規則文件（任何層級的 `AGENTS.md`／`CLAUDE.md`）、資源與建置設定（`scripts/cargo-limit.sh`、`oh-my-moda/.cargo/**`、`oh-my-moda/rust-toolchain.toml`）、任何層級的 `.gitattributes`／`.gitmodules`、檔名含 secret／token／credential／key（不分大小寫子字串，寧可誤判）、新增或改動的符號連結（mode 120000）任一項 → **user-merge**（`pr/*` 另加程式碼；task／fix 另加 `next.md`／`changelog.md`）；其餘 **auto**（含 `scripts/py/**`、`scripts/*.sh`、`.claude/skills/**`、`tasks/**`、`handoff/**`、`docs/**`、README）。推 main（push_policy，類別 push）仍沿用 2026-12-09 的較寬清單：流程腳本與 skill 須走 PR，不得直接推 main。git diff 失敗一律視為分級失敗（不當成空 diff）。
  - review PASS 且 auto → 下述合併；user-merge → **不合併**：`pr-merge.sh` 回 `PR WAIT #<n> <url> <head> user-merge（敏感路徑：<前 3 個>）`，並在 PR 留一次結構化留言（同一 head 一次，狀態檔 `docs/coordination/.pr-comment-<n>-usermerge-<head>`），等使用者在 GitHub 按 Merge（**只能選 Create a merge commit**）；使用者合併後推進器照「已合併」處理。
- **通過**＝以下任一（且分級為 auto；user-merge 只認使用者在 GitHub 合併）→ 推進器規則 10b 在背景執行 `batch-done.sh`（同一批次 flock 序列化），以 `gh pr merge --merge --match-head-commit` 合併、本機 main fast-forward 到合併結果，並通知 platform 看結果做清理與後續：
  - review agent PASS（pr-merge.sh 只留結構化留言：Head 與 PASS）；
  - 使用者在 GitHub 按 Merge（只能選 Create a merge commit；squash／rebase 會破壞 release.sh 依 `Merge branch '<TaskID>-…'` 的任務辨識，腳本偵測到即 FAIL 交 triage）。
  - GitHub 上的 Approve（`reviewDecision`）不是核准來源（2026-12-09 coordinator 裁決移除）。
  - 主 tree 不做真合併；主 tree 有未提交程式碼時回 WAIT，清理後重跑沿用同一個 PR。已合入後重跑 batch-done.sh 回報 PASS（已合入）。
- **使用者退回優先**：Close PR、Request changes 或使用者加 label `review-fail` → 自動寫 `handoff/PR-<n>-review-fail-pm.md`（GitHub 意見與 review 判定以 > 引用），推 PM 逐任務裁決（需求面協同 SA）：修正（寫或追加 `<TaskID>-verify-fail.md`＋分類）、放行（下一輪重送）、撤下。PM 在 Reply 區最後寫 `**裁決完成：**` 後，推進器以 `batch-abandon.sh` 撤下批次。
- **review agent FAIL**：
  - 清單每行都能解析 → pr-merge.sh 加 label `review-fail`＋結構化留言（Head、FAIL、TaskID｜分類）；清單內的本批任務寫 `handoff/<TaskID>-verify-fail.md`（已存在就追加 `## 重驗：PR review 退回` 段，保留暫停與釐清紀錄；review 意見以 > 引用、截斷）。
  - 分類照清單：實作缺陷 → 推進器開 swe-N 在原分支修；需求待釐清 → PM 走 CLARIFY 程序（需要改 REQ 時協同 SA）。
  - 推進器隨即以 `batch-abandon.sh` 關 PR、撤下批次並寫報告；未列出的任務下一輪重新批次；不需人工裁決。
  - 清單中不在本批的 Task ID 忽略；清單有無法解析的行或沒列任務 → 改走 PM 裁決單。
  - **review 誤判與重審**（2026-12-29，PROC-review-claim-vs-ci）：review 提示以「測試會失敗」作為 FAIL 理由時，送提示前先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以「測試會失敗」為 FAIL 理由，須改判或改用正當理由；CI 尚未跑完則等 CI 結果後再判定。誤判的重審方式：由 lead 在 `handoff/<TaskID>-verify-fail.md` 寫明誤判依據（附 CI run 與 job 編號、被誤判的測試名），並**刪除 `.pump/review-verdict-<n>-<head12>` 狀態檔**（由 lead 或其指派的 coordinator 執行，`rm` 即可；該檔由 `pr_lib.record_verdict` 保存，存在時 `review-start.py` 會以「已有判定」Skip，不重開 review tab），之後再以 `review-start.sh <batch id|pr/<slug>|<TaskID>-…> <PR 編號> <PR head 40 位>` 讓同一個 head 重新 review 一次（開新的 review tab，原判定保留，不自動覆寫）；lead 不自行改判定，重審結果由新開的 review tab 判定。PR #937 不需要清除狀態，它會以新 head 重審。
- **模式**：一般模式（batch-done.sh）推送、開 PR、合併；`--check`（推進器）不推、不開、不合併，只做冪等的自動整理（關閉過期 OPEN PR、套用 review FAIL、user-merge 留言）；`--status` 完全唯讀。實作 `scripts/py/pr_merge.py`（`pr-merge.sh` 只留一行呼叫；檔頭為完整規格）。
- **失敗**：`PR FAIL` 標明
  - 持續性（過期 PR 已合併、gh 未登入等 `--check` 也會看到的原因）→ 交 triage，原因排除前不要重跑；
  - 暫時性（推送、開 PR、合併、刪遠端分支）→ 可重跑；連續 3 次寫 `handoff/BATCH-<id>-pr-fail-triage.md` 交 triage。
  - 同一原因只記一次 log。
- **觸發事件與備援間隔**：
  - 規則 10b：觸發＝批次分支 ref 變動、handoff 寫入（review 單比快取新且已有 `**Review：**` 行即重查）；GitHub 端沒有本機事件來源，備援每 3 分鐘最多查一次；結果（含 `PR FAIL`）一律走快取、狀態改變才寫 log；`PR FAIL` 推 triage、不催 platform。
  - 規則 10c（關 review tab）：觸發＝handoff 寫入、herdr agent idle 事件；備援＝推進器 600 秒定時。以分頁紀錄逐行的 pane 辨識各自的 review tab（**逐分頁判斷**：各自關閉、各自逾時回收，互不影響）；判定成立、或審查對象已結束（批次單不再進行中；`pr/*` PR 已不是 OPEN 或 head 已變動）且 tab 已開 ≥120 秒 → 閒置時關 tab；未判定且已開 ≥120 秒 → 推它補完（判斷在 `scripts/py/pr_pump.py review-tabs`，每行一個分頁的動作）。
- 合入 main 後不出版，部署由推進器跟隨 main（release.md 首節）。最後一行 `BATCH-DONE PASS／FAIL／WAIT`。
- agent 不得自行 `gh pr merge／create` 或以 `gh api` 改遠端（git-guard 擋）。
- 之後移除通過任務的 worktree／分支與批次 worktree。

### 3.7 結束本輪
- 寫批次報告 `docs/batches/<id>.md`（含出版結果；每個 PASS 任務附一句使用者看得到的變化，供 PM 寫 changelog）。
- 有使用者入口的功能時在 `docs/usage.md` 寫**使用方式教學**。
- 兩檔一起 commit（main tree，只提交這兩檔），通知 lead。
- **platform 不寫 changelog、不送【版本更新】**。報告 commit 後推進器才會開下一輪。
- platform 不修改程式碼（測試報告、QA、批次報告除外）。

### 3.8 無法判定的合併單（原 4a，由 lead 裁決）
推進器判為 unknown（無任務 worktree、main 也無其程式碼 commit）持續 30 分鐘（`MERGE_UNKNOWN_GRACE`）→ 推 triage 執行 `handoff/MERGE-UNKNOWN-procedure-lead.md`（檔名沿用；pump.sh 推 `$TRIAGE`）：作廢就移到 `handoff/archive/`（附理由）；續做就補 `**Worktree:**` 欄讓推進器判為 pending；結果寫在程序單 Reply。

### 3.9 合入定義（原 5）
任務合入＝task PR 的 merge-guard、CI、review 通過，經 pr-merge.sh 以 `gh pr merge` 合入 main、本機 main 已同步、platform 收尾完成（worktree／分支已清理）；之後由出版流程處理（回退用批次：在批次 worktree build＋test＋驗收通過、經 batch-done.sh 合入 main）。

### 3.10 非批次 PR（coordinator 的 `pr/<slug>`）
使用者 2026-12-08：「現在修改應該都是送 PR」「platform 應該是處理 PR merge 到 main」。
- **review 與合併（使用者 2026-12-09 核准；2026-12-12 改由 platform 合併）**：`pr/*` PR 與 task PR 相同——review tab 判定 → 推進器推 platform 執行 `scripts/pr-merge.sh pr/<slug>` 合併；合併**接在既有的 pr-land.sh 上**（review 判定 PASS 視同核准登記，其餘判定——CI、先推 main、merge commit、index.lock、本機 main 同步——全部沿用 pr-land.sh，不另寫一套）；碰資源類／策略面只審不合。`pr/*` 的 user-merge＝§3.6「合併分級」清單 ∪ 程式碼（下方路徑分類的 REQUIRES-USER＝同一份清單的路徑型部分，同在 `scripts/py/pr_policy.py`），等使用者在 GitHub 按 Merge（只能選 Create a merge commit；合併後規則 10d 列 SYNC、推 platform 執行 pr-land.sh 同步本機 main）。
  - 推進器規則 10b-pr（`scripts/py/pr_pump.py`，背景掃描，每 `PR_POLL`＝180 秒最多一次；review 單寫回且有 `**Review：**` 行時 30 秒內重掃）：掃 GitHub 上 OPEN、head 分支符合 `PR_RE`、非 fork、base main、**作者＝`gh api user` 的登入帳號**（所有角色共用使用者的帳號；其他帳號或 fork 的同名分支不處理）的 PR，依編號由小到大 `pr-merge.sh --check`：
    - `PR WAIT`（無附註）且目前 head 沒有成立的判定 → `review-start.sh pr/<slug> <n> <head>` 開 review tab。**名額**：分頁數已達 `REVIEW_CAP`（預設 3）、或批次 PR 正在等 review（批次優先，批次占一個名額）→ 不開，下一輪再排；同一 PR head 已有分頁 → 不重複開；空位依下列排序一次開到滿（佇列 5 張、上限 3 → 開 3 張）（擋出版的先審〔`review_prio.py`：出版線修正分支、backport 分支、出版阻斷單的任務〕，其次 lead 優先清單 `docs/coordination/review-priority.txt` 依檔案順序，同級等最久者先審）；同一 head 600 秒最多試一次。判定寫入後由審查快速路徑（`review_next.py`，automation.md 規則 10c）在事件觸發時關 tab、開下一張，不等推進器整輪。
    - `PR APPROVED`（review PASS、auto，且 `PRLAND_REVIEW=1 pr-land.sh --check <n>` 為 READY）→ worker 不合併；scan 推 platform 執行 `pr-merge.sh pr/<slug>`（一般模式）→ 腳本內以 `PRLAND_REVIEW=1 pr-land.sh <n>` 合併並同步本機 main。
    - `PR WAIT … user-merge（敏感路徑：…）`／`PR WAIT … pr-land：<pr-land 的 WAIT／FAIL>`（CI 未完成、衝突、重疊…；FAIL 由 pr-land.sh 通知 coordinator）→ 不動作（user-merge 已在 PR 留言一次）。
    - **核准來源**（`pr_lib.py approval`，pr-land.sh 判定第 5 項；2026-12-09 coordinator 裁決停用 pr-approve 自行核准、移除 GitHub Approve）只有一種：環境 `PRLAND_REVIEW=1` 且 review 判定 PASS 且 PR diff 依 pr_policy 為 auto。`PRLAND_REVIEW=1` 只由 pr-merge.sh 帶：pr_merge.py 與 pr-land.sh 放行 platform tab 的 pane（`pr_lib.platform_pane`）與推進器背景程序，其他 moda agent 工作階段（`ANTHROPIC_BASE_URL`／`OMMD_BASE_URL`＝127.0.0.1:4000）或 herdr pane（`HERDR_PANE_ID`）一律不核准；git-guard 也擋 platform 以外的 agent 執行 `pr-merge.sh pr/*`，並擋任何 agent 設定 `PRLAND_REVIEW`（guards.md）。推進器在 herdr pane 內啟動（例：coordinator-watch.sh）也沒關係：`pr_pump.py` spawn 的背景 worker（與它啟動的 review-start.sh）會去掉 `HERDR_PANE_ID`／`HERDR_TAB_ID`／`HERDR_ENV` 並標記 `OMMD_PUMP_WORKER=1`（保留 `HERDR_SOCKET_PATH`，仍可呼叫 herdr），2026-12-12 起 worker 不再合併 APPROVED 的 PR（只做已合併 PR 的收尾）。規則 10d 的 `--scan` 不帶旗標，所以 10d 只處理同步。直接以 `PRLAND_REVIEW=1` 執行 pr-land.sh 也繞不過敏感路徑。敏感路徑只等使用者在 GitHub 按 Merge → PR 為 MERGED，pr-land.sh 只做本機同步。舊登記檔 `/home/ubuntu/.local/state/oh-my-moda/pr-approved/<n>` 一律忽略：只在一般模式（非 `--check`／`--scan`）同一內容記一行 log（`pr-land #<n> 忽略舊核准登記 …`），不刪。
    - review FAIL → `pr-merge.sh` 加 label `review-fail`＋結構化留言（同一 head 一次）＋寫 `handoff/PR-<n>-review-fail-coordinator.md`（新 head 再被退回就追加一段）→ 推進器以【回覆 coordinator】推 coordinator（同一 head 一次）。coordinator 在原分支修正後以 pr-open.sh 重推，新 head 自動重審；本腳本加的 label 在新 head 通過時移除。使用者 Close／Request changes／自己加 label → 同樣寫 coordinator 單。
    - `PR FAIL`（作者不符、gh 未登入…）→ 推 triage（同一原因 1 小時一次）。
  - `pr-merge.sh` 對 `pr/*` 只做 `--check`／`--status`／合併：分支由作者自己推、PR 由作者以 pr-open.sh 開，沒有 PR → `PR NONE`（一般模式也不推不開）；批次專屬步驟（過期 PR、verify-fail、撤下批次）不適用。
  - 2026-12-08 的舊路徑（coordinator 以 pr-approve.sh 自己核准、規則 10d 推 platform 合併）與「作者、審查者、合併者分開」衝突，2026-12-09 coordinator 裁決停用：`pr-approve.sh` 只印「已停用，改由 review tab」並 exit 1。
- **範圍**：coordinator 的腳本、hooks、CI（`.github/`）、流程文件（`.claude/skills/`、`tasks/`、`AGENTS.md`、`docs/`）。**程式碼**（`lib-batch.sh is_code_path`：任何層級的 `crates/`、任何 `Cargo.toml`／`Cargo.lock`、任何 `*.rs`（含 `build.rs`）——含 `oh-my-moda/`、`oh-my-moda-skills/`、巢狀 `oh-my-moda/oh-my-moda/` 與 repo 根）一律走 swe → 合併單 → 批次，pr-open.sh／pr-land.sh 都拒絕（pr_policy 另把程式碼列為 `pr/*` 的 user-merge，作為縱深防護；正常流程在 pr-open.sh 就被擋下）；主 tree 程式碼寫入由防護擋下（見 guards.md），用同一定義。
- **路徑分類**（`lib-roles.sh pr_path_class`，實作 `scripts/py/pr_policy.py path_class`，2026-12-12 改與分級同一份清單；以 `merge-base origin/main <head>` 為準、`git diff --no-renames`：改名的舊路徑也列入，避免把程式碼或受保護檔改名移出分類）：
  - **不需使用者核准**：程式碼與下列 REQUIRES-USER 以外的一切（`scripts/**`、`.claude/skills/**`、`tasks/**`、`handoff/**`、`docs/**`、README…）。
  - **REQUIRES-USER**（仍可走 `pr/`，但 review PASS 不自動合併，須使用者在 GitHub 按 Merge）：§3.6「合併分級」清單的路徑型部分（`pr_policy.policy_path_reason`：防護／權限／CI 策略、`scripts/py/pr_policy.py`、`AGENTS.md`／`CLAUDE.md`、`scripts/cargo-limit.sh`、`oh-my-moda/.cargo/**`、`oh-my-moda/rust-toolchain.toml`、`.gitattributes`／`.gitmodules`）。理由：這些是資源類／策略面，coordinator 自己改自己合等於沒有審查（2026-12-09 審查 S3；2026-12-12 使用者收斂範圍）。
- **不在此限**（照舊直接 commit 到本機 main）：推進器規則 11 自動提交的 `handoff/*.md`、各角色依程序 commit 的文件（批次報告、`docs/usage.md`、PM 的 backlog／changelog／`release-plan.sh`、出版與部署紀錄）。
- **流程**：
  1. coordinator 在拋棄式 worktree 開分支：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b pr/<slug> <路徑> main`（slug：`^[a-z0-9][a-z0-9._-]{0,60}$`），改檔、測試、commit（行為與 reference 檔同一 commit）。
  2. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/<slug> "<標題>" <說明檔>`：說明檔以 realpath 解析須在 `/tmp/claude-<uid>/` 或 `oh-my-moda-wt/` 底下、≤64KB，標題＋說明先過 `gitleaks stdin`（沒有 gitleaks → FAIL）→ 推本機 main（`lib-roles.sh push_main`：push-remote.sh exit 0＝OK／SKIP 才繼續）→ 路徑檢查 → `push-remote.sh --branch pr/<slug> --quiet` → 沒有 OPEN PR 就 `gh pr create --base main`，有就更新。改了再 commit、重跑同一指令即更新 PR。最後一行 `PR OPEN #<n> <url> <head>`。
  3. **審查與核准**：推進器規則 10b-pr 開 review tab 審查（見上）；PASS＋auto → `pr-merge.sh` 經 `PRLAND_REVIEW=1 pr-land.sh` 合併。coordinator 不核准（`pr-approve.sh` 已停用）。git-guard 仍擋 moda agent 執行 pr-open.sh、以 `HOME=`／`GH_CONFIG_DIR=`／`XDG_CONFIG_HOME=` 改寫環境執行 pr-land.sh／push-remote.sh。
  4. user-merge：使用者在 GitHub 按 Merge（只能選 Create a merge commit）→ 推進器規則 10d（`pr-land.sh --scan`，背景，不帶 `PRLAND_REVIEW`）列 `PR SYNC #<n>` → 推 platform 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-land.sh <n>` 同步本機 main。
- **pr-land.sh 判定**：head 分支 `^pr/`、base main、非 fork、OPEN、mergeable；不動程式碼；CI＝`ci-result.sh --pr <n> --timeout 0 --baseline <merge-base origin/main> --require scripts-e2e,lint` 為 PASS／NOREGRESS（main 的 build-test 有既知失敗，只擋新失敗）、判定的 run commit＝PR head，且該 run 的 **scripts-e2e、lint job 都存在且 conclusion＝success**（skipped／cancelled／不存在不算；ci.yml 對 `pr/` PR 一律跑 scripts-e2e）；核准（`PRLAND_REVIEW=1`＋review PASS＋auto，見上）；主 tree 沒有和 PR 改動重疊的未提交檔。`CI ERROR 無基準：`（merge-base 太舊，main 往回 10 頁的 push run 都沒有祖先且有 build／test 結果的 run，2026-12-23 PR #616／#602）→ **FAIL**（同一 head 快取、通知 coordinator 一次：pr/ 分支合入最新 main 後 pr-open.sh 重推），不當暫時性錯誤每輪重試；其他 `CI ERROR` 照舊 PR ERROR。
  - **只看重疊**的理由：主 tree 長期有其他角色未提交的改動（index 已 add、未追蹤檔），一律要求乾淨會永遠等不到；而 `git merge --ff-only` 只在改動檔與這些檔重疊時才會失敗，所以只擋重疊。
  - 同一 (PR, head) 的 CI 失敗結果快取，不重跑 ci-result；gh 呼叫一律 timeout 60。
- **順序**（2026-12-09 審查 C5）：**判定全部通過才寫入**——上述判定（CI、核准、路徑分類、重疊）加上 `git merge-tree --write-tree main <head>` 無衝突（有衝突 → FAIL）、主 tree 在 main，任一不過就結束，不推本機 main、不寫 GitHub。fetch origin main 合併前只做一次（`--scan` 在外層 fetch 一次、子程序沿用，repo 名以 `PRLAND_REPO`／`CI_REPO` 傳入）。
- **合併**：origin/main 不是本機 main 的祖先（有人在 GitHub 上直接合併過，e2e S27）→ 先以下述同步方式把 GitHub main 併入本機 main（有衝突 → WAIT）→ 推本機 main（`push_main`：exit 0＝OK／SKIP 才繼續，否則 WAIT）→ 本機 main＝origin/main＝GitHub main → merge-tree 以最新本機 main 再驗一次 → 合併前再讀一次 PR（OPEN、base main、head＝判定的 head、核准結果不變）→ **寫同步標記前一刻**檢查 `.git/index.lock`（存在 → WAIT，不先在 GitHub 合併，e2e S06；此後到 `gh pr merge` 之間沒有網路呼叫）→ 寫同步標記 → `gh pr merge --merge --match-head-commit <head>`（只用 merge commit）。推進器規則 11 在 pr-land.sh 持有 `.pr-land.lock` 時不自動 commit，避免推送後到 ff 之間本機 main 分岔；push-remote.sh 一般模式在鎖被其他程序持有、或 origin/main 不是本機 main 祖先時回 `PUSH SKIP …（等 pr-land 同步）` exit 0、不通知 triage（pr-land.sh 自己呼叫時繼承持鎖的 fd，不受限）。
- **合併後**：呼叫 `gh pr merge` **之前**就寫 `docs/coordination/.pr-land-sync/<n>`（merge commit、失敗次數、原因、head；沒合併成功且 PR 仍 OPEN 才移除），避免合併成功後被中斷就沒人同步；`--scan` 另以兜底列出「GitHub 已 MERGED、merge commit 不在本機 main」的 `pr/` PR（沒有標記也列 SYNC）。確認 MERGED 後→ 驗證 merge commit（≥2 親代、含 head）→ 刪遠端 `pr/` 分支 → 本機 main 同步：本機 main 是 merge commit 的祖先 → `git merge --ff-only`；分岔（本機有 GitHub 沒有的 commit——推進器規則 11 每 5 分鐘自動 commit 交接單，是常態，e2e S11b／S27）→ `git merge-tree --write-tree` 無衝突就建同步 commit（第一親代＝本機 main、第二親代＝merge commit）再 ff，不 reset、不遺失 commit；真正衝突才 SYNC-FAIL。之後任何失敗 → `PR SYNC-FAIL #n <原因>`（照實：index.lock、主 tree 未提交檔擋住、主 tree 不在 main、本機 main 與 merge commit 衝突、squash 合併…），通知 coordinator「已合入 GitHub，本機同步失敗」；推進器每 30 分鐘推 platform 重跑，連續 3 次以【上報使用者】推 coordinator。本機 main 與 merge commit 衝突不自動解，交 coordinator 裁決。
- **結果**：`PR MERGED #<n> <merge commit>`；PENDING／未核准／head 變動／mergeable 未知／重疊 → `PR WAIT`；gh 暫時失敗、CI ERROR → `PR ERROR`（--scan 連續 3 輪才通知）；CI 失敗、job 未成功、衝突、fork、批次或非 `pr/` 分支、base≠main、動程式碼 → `PR FAIL`，以【回覆 coordinator】通知（同一 head 一次）；已合併重跑 → `PR MERGED …（已合入）`，只做同步。合併成功清除該 PR 的通知與快取紀錄。PR 已 CLOSED（未合併）而留有同步標記 → 刪除標記並通知 coordinator 一次（一般模式與 `--scan` 皆同；`--scan` 印 `PR CLOSED #n …`）。所有通知訊息去控制字元並以 UTF-8 字元安全截斷（`lib-roles.sh safe_text`）。
- platform 不得直接 `gh pr merge`（一律經 `pr-merge.sh`）；批次 PR（`batch-*`）仍只走 §3.6。

### 3.11 main 的 CI 壞了（2026-12-16：PR #218 合入後 main lint 失敗，所有 OPEN PR 的 CI 跟著紅、被當成 PR 的錯退回；修正單找不到 worktree、swe 名額滿，約 1 小時沒人修）
實作：`scripts/py/main_broken.py`（檔頭為正本）。
- **PR 不背鍋**（pr-land.sh 的 `pr/*`、pr_merge.py 的 task／fix PR）：PR 的 CI FAIL 與 main 自己的失敗相同 → `PR WAIT #<n> … CI 失敗與 main 相同（main <sha12> 壞了，run <id>；等 main 修好後自動重新判定）`，不寫 verify-fail、不快取、不通知作者；記 `.pump/main-broken-<n>`（head、main commit、run）。
  - main 狀態＝origin/main **最新一個已完成**（success／failure／timed_out；cancelled 略過）、**有跑 cargo test** 的 push 或 workflow_dispatch run（2026-12-24 起納入手動 run：它的 ci-diff-base 為空、一律實跑，不以 `--branch main` 查；修正的 push run 被取代時，手動觸發一次即可解除紅燈）。略過 cargo test 的 run（ci.yml changes job「略過：只改文件」，ci-result.sh 印 `SKIPPED`〔jq `.skip`〕且擋的 job 沒失敗）**不算綠也不算紅**，往更舊找；success run 以 `ci-result.sh --sha <commit> --branch main --timeout 0 --require ''` 判，記 `.pump/run-verdict-<run>`＝skip／pass（永久）；最近的 run 都略過 → unknown。下面「已修」③ 與 triage 單的「上次綠」同樣不把略過的 run 當綠（2026-12-20：815599e00／be80dd119 只改文件被當上次綠，同一 d060 失敗連開 3 張 triage 單〔28a37c105b61、93a593a0b9cf、72d19985fa82〕）。失敗時以 `ci-result.sh --sha <該 commit> --timeout 0 --require scripts-e2e,lint` 取 JOB／FAILED／ABORT（快取 `.pump/main-ci-state` 120 秒）。ci-result.sh 判 `CI PASS`（只有不在 `--require` 的 job 失敗，例 `windows-build`）→ main 算綠（`nonblocking` 列失敗的 job），並記 `.pump/run-verdict-<run>`＝pass，下面「已修」③ 與 triage 單的「上次綠」都把該 run 當綠（2026-12-19：main 的 windows-build 持續失敗、CI PASS，仍對每個 main commit 開 MAIN-CI-fail triage 單〔8eead3b2be0d、866d75a65776、7476e7acc4c3〕，triage 每張都判不需修）。擋不擋只看 ci-result.sh 的 `--require`，不另列清單。
  - 相同：`job=` 的每個 job 在 main 也失敗；`tests=`／`NEWFAIL` 的鍵都在 main 的 FAILED；`abort=` 的目標都在 main 的 ABORT；`build` 且 main 也是 build 失敗。job 粒度無法分辨「PR 自己也弄壞同一個 job」：main 修好後重判就會現形。
  - main 修好（最新已完成的 main run 為 success）→ 同一 PR 每輪重判不再相同，照舊 FAIL／退回，並附提示：PR 的 CI 是跑在壞掉的 main 上（`gh run rerun` 沿用舊 merge ref，沒用），請在分支 `git merge origin/main` 後重推觸發新 CI。`pr/*` 由 pr-land.sh 的 FAIL 通知（`pr_lib.land_fail_msg`）帶給 coordinator，以 pr-open.sh 重推；task／fix 寫進 verify-fail，推進器規則 10 以 swe-fix-start.sh 開 swe 處理。推進器不代為合併 main 進任務分支。
- **多分支共同失敗也不背鍋**（2026-12-19：main 的 instance 測試有跨 process 競態，但 main 近期只改文件、CI 略過 cargo test 而一直綠，main 狀態看不到；PR #351〔純腳本〕與 SA-201 都被判 `CI NEWFAIL` 退回、task PR 被算輪數）：與 main 不相同時，`main_broken.shared_fail` 再查：PR 的失敗為 `tests=`／`NEWFAIL`（鍵 K），本 repo 最近的 pull_request run 中**其他 head 分支各取最新一個已完成的 run**，失敗且在 24 小時內（`SHARED_HOURS`；最多 `SHARED_MAX_RUNS`=6 個，各以 `ci-result.sh --sha <head> --timeout 0` 取 FAILED 鍵，以 run id 快取 `.pump/run-fail-<run>`）；K 的每個鍵連同本 PR 在 ≥`SHARED_BRANCHES`=2 個不同分支失敗 → `PR WAIT #<n> … CI 失敗為多分支共同失敗（…），不是此 PR 的錯，不必在分支修：main 有新合入後推進器自動併 origin/main 重推、重新判定（handoff/CI-shared-fail-lead.md）`：不寫 verify-fail、不算輪數、不通知作者，`.pump/main-broken-<n>` 的 main 欄記 `shared`；寫 `handoff/CI-shared-fail-lead.md` 交 lead（同一張單；已列過的 run 不重複追加，新的 PR／run 追加在檔尾）。其他分支併 main 重推後最新 run 不再失敗、或超過 24 小時 → 不再成立，照舊退回並附「併最新 main 重推」提示。WAIT 期間 main 已前進（origin/main 在該 PR 失敗 run 建立之後有 PR 沒有的 merge commit，例：修正 PR 合入）→ `scripts/py/shared_recheck.py` 自動併 origin/main（merge-tree＋commit-tree，無衝突才做）、經 `push-remote.sh --branch` 重推 PR 分支觸發新 CI（不 force、不 `gh run rerun`；同一 head 600 秒一次；本機分支不是 PR head、worktree 有未提交改動或衝突 → 不動，只記 patrol.log）。2026-12-19：#384／#385 同一 autocompact 測試失敗，修正 #383 16:17 合入，head 不變的 #384 仍 WAIT 一小時被判 STALE，coordinator 手動併 main 重推才解開。
- **MAIN-CI-fail 修正單自動開 worktree、優先派**：triage 裁決修正時寫 `handoff/MAIN-CI-fail-<sha12>-verify-fail.md`；推進器規則 10 每輪 `main_broken.py fix-dispatch`：7 天內的單由新到舊，**跳過已修的單**（輸出 `MAINFIX SKIP <ID> 已修（…）`；① `handoff/archive/<ID>-merge-platform*.md` 存在 ② 單的 mtime 之後 main 有分支 `<ID>-*` 的 merge commit ③ ID 帶的 commit 之後 main 有綠的 push run——2026-12-17：41b923d90cb2 已修、PR 紀錄已歸檔，main 為別的原因變紅後推進器仍連派 3 個 swe，只產出筆記 PR #236／#251）；第一張未修的單還沒有 PR 紀錄（`<ID>-merge-platform.md`）且 main 仍是紅的 → `swe-fix-start.sh <ID>`（同一 ID 300 秒最多一次）。單有 `**偶發：** <理由>` 行（偶發測試，triage 仍裁決要修；2026-12-24 PUMP-flaky-mainci-dispatch）→ ③ 不算已修、main 不是紅的也派，名額照一般 CAP（`--no-overflow`）；沒有此行而因 main 已綠不派 → patrol.log 同一單記一行（規則見 automation.md 規則 10）。swe-fix-start.sh 對 `MAIN-CI-fail-*`：找不到 worktree → `main_broken.py fix-worktree` 從 **origin/main** 開 `<ROOT>-wt/<ID>-<label>`（分支 `<ID>-<label>`，`--no-track`）；swe 名額可到 **CAP+1**（main 擋住所有 PR，優先於一般任務）。開出 PR 後由規則 10 一般路徑處理（同樣 CAP+1）。
- **main 紅了卻沒有單 → triage**（2026-12-17：qa 在主 tree 直接 commit 的驗收腳本 SA-083.sh 有 shellcheck error，main 的 lint 紅了約 1.5 小時；MAIN-CI-fail triage 單原本只在 task PR 合入後由 pr_pump 寫，沒人知道）：fix-dispatch 沒有派 swe 時接著檢查（300 秒一次）：main 最新已完成的 push run 失敗且 ci-result.sh 不是 `CI PASS`（commit S；只有不擋的 job 失敗不算，見上）、沒有未修（判定同上）的 `MAIN-CI-fail-*-verify-fail`／`-triage` 單、S 不是等 pr_pump 判定的 task PR merge commit → 寫 `handoff/MAIN-CI-fail-<S12>-triage.md`（與 pr_pump 同格式，`main_broken.triage_ticket`；內容：ci-result.sh 的失敗 job／測試行、上次綠的 run 之後的 commit〔作者：標題〕），同一 S 一次（`.pump/main-red-triage-<S12>`），輸出 `MAINFIX TRIAGE <ID> <路徑>`。**失敗簽章去重**（同上 3 張單）：簽章＝排序後的失敗測試鍵（沒有 → ABORT 目標 → build → 失敗 job），寫單時記 `.pump/main-red-sig-<S12>`（舊單沒有 → 解析單內 `> FAILED`／`> ABORT`／`> JOB … failure` 行）；未修的 triage 單（Reply 寫「不需修」等某個 PR 仍算未修，直到之後有跑 cargo test 的綠 run 或修正分支合併／歸檔）簽章相同 → `MAINFIX SKIP <ID> 同一失敗已有 <單>`，不開新單（patrol.log 同一 S 記一次）；兩邊簽章都有且不同 → 照開新單；任一邊沒有簽章 → 照舊擋；推進器規則 3c 推 triage。預防：主 tree 直接 commit 的驗收腳本由 git pre-commit 先跑 `shellcheck -S error`（guards.md）。

## 4. 退回
| 來源 | 分類 | 推進器動作 |
|---|---|---|
| task／fix PR merge-guard／CI FAIL | 實作缺陷 | pr-merge.sh 寫／追加 verify-fail（下兩列處理），label `merge-fail`（merge-guard）／`review-fail`（CI），PR 保持開著；同時通知 platform |
| task PR 與 main 衝突（CONFLICTING） | 實作缺陷 | 推負責該分支的 swe tab 在自己的 worktree 併 main 解衝突重推；沒有 swe tab → 衝突退回段寫入 verify-fail，規則 10 swe-fix |
| review agent FAIL（逐任務清單） | 照清單 | pr-merge.sh 寫／追加 verify-fail（下兩列處理）；批次（回退用）另以 batch-abandon.sh 撤下 |
| 使用者退回 PR／清單無法採用 | — | 推 PM 執行 `PR-<n>-review-fail-pm.md`，`**裁決完成：**` 後撤下批次 |
| verify-fail／驗收 FAIL | 實作缺陷 | `swe-fix-start.sh`／`swe-redo-start.sh` 開 dev-N |
| 同上 | 需求待釐清 | 推 PM 執行 `CLARIFY-procedure-pm.md`，出現 `**釐清完成：**` 後才派 |
| verify-fail 有 `**暫停：** <理由>` | — | 不派、不推 triage，patrol.log 同一暫停行只記一次（刪該行恢復；automation.md 規則 10） |
| PR 紀錄有 `**暫緩合併：** <理由與解除條件>`（§3.0 第 4a 步） | — | 審查與 CI 照常；通過也不合併、不催（寫入者 PM／lead 刪該行恢復） |
| 合併單無法判定 30 分鐘 | — | 推 triage `MERGE-UNKNOWN-procedure-lead.md`（§3.8） |
| 合併非衝突錯誤 | — | `BATCH-<id>-merge-fail-triage.md` 交 triage |
| 測試失敗無法歸因 | — | `BATCH-<id>-test-fail-triage.md` 交 triage，本批不合入 |
| 退回的 task PR（review-fail）等 swe 名額／等裁決 ≥24 小時、沒有 swe 在修 | — | 推進器規則 16（pr_gc.py）推 lead 重新裁決：作廢以 pr_close.py 關閉，或提高優先搶佔名額；≥48 小時另推 coordinator【上報使用者】（使用者 2026-12-14） |

## 5. 需求入口、變更控制、驗收、QA 抽審（原 §4.2 A～D，依 CMMI REQM／RD／PPQA）

**A. 需求單一入口：PM（REQM SP1.1、SP1.4）**
1. 所有會產生工作的需求都必須先登錄在 backlog（`oh-my-moda/docs/requirements/backlog.md`）；**lead 不得派 backlog 中不存在的任務**。
2. `Source` 欄必填：`user`（使用者直接提出，經 SA／PM／Lead）、`sa`（REQ）、`defect`（開發／部署發現的缺陷）、`internal`（流程／基礎建設）、`change`（變更單）。
3. 使用者需求（§4.3）：使用者直接找 SA（業務／功能）、PM（合約成本時程）或 Lead（技術異常營運）。接收角色記下使用者原話與日期；SA 寫 REQ 交 PM，Lead 判定要修的請 PM 登錄；PM 登錄（Source=`user`）並排序，再交 lead。
4. 缺陷：swe／platform 先報 lead；lead 決定要修時，請 PM 登錄（Source=`defect`）再派工。

**B. 變更控制（REQM SP1.3）**——適用：改變既有 REQ 範圍、跨多個 crate／目錄的變更（如改名）、推翻已 Done 項目。
1. PM 登錄變更列（ID 用原任務 ID 或 `CR-NNN`，Source=`change`），狀態 `Pending-Impact`。
2. lead 寫影響評估 `handoff/<ID>-impact.md`：受影響檔案／crate 數（附 `rg -c` 實測）、與進行中任務的衝突、前置條件、回滾方式。
3. PM 依影響評估排序並改為 `Pending`；之後才可派工。

**C. 驗收（RD SP3.5）**——狀態流 `Pending → In Progress → Deployed → Done`（失敗 `Redo`）。**qa 執行驗收測試、PM 判定**。
1. DEPLOY PASS 後，lead 把 backlog 標為 `Deployed`（不直接標 Done）。PR 合入 main 不標 Deployed；合入後維持 In Progress，含該 commit 的 main 部署 PASS（`deploy-ommd.sh --main`）後 lead 才標 Deployed（2026-12-20：SA-251 合入 main 就標 Deployed，qa 測不含該任務的執行檔假 FAIL；只改 scripts/、.claude/、docs/ 的任務合入即生效，例 D-031）。
2. **qa 實測**（`handoff/ACCEPT-procedure-qa.md`）：
   - Read 該任務 REQ 驗收條件，在沙盒逐條用**已部署的 ommd** 實測（經 `scripts/py/moda_env.py` 注入 moda 金鑰，使用者 2026-12-13；直接跑會被 proxy 以沒有金鑰擋下）；只能看原始碼的條件註明「原始碼證據，未黑箱」。
   - 寫 `oh-my-moda/docs/acceptance/<TaskID>.md`（逐條 ✅/❌/⏭＋真實輸出），最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`，每項各自 commit。qa 不判定、不改 backlog。
   - **驗收腳本納管**：每項另寫可重跑的 `oh-my-moda/tests/acceptance/<TaskID>.sh`（沙盒路徑＋執行檔名為參數，每條印 `PASS|FAIL|SKIP <#>`，有 FAIL 則 exit 1），與驗收檔一起 commit；PM 判定時沒有腳本＝證據不足。
   - **回歸**：部署 PASS 後推進器規則 6b 以 `scripts/regress-acceptance.sh` 在新沙盒重跑全部腳本（同一部署 hash 一次），報告 `oh-my-moda/docs/bootstrap/regress-<hash>.md`；新出現的失敗寫 `handoff/REGRESS-<hash>-triage.md` 交 rel-triage（出版專用臨時 tab，推進器規則 3c）。受測與基準執行檔在開始時複製成固定副本並驗版本（`scripts/py/regress_pin.py`），整輪只測副本；中途部署換掉執行檔不影響本輪，報告首行記固定版本、另註明中途更換。每支腳本預設以空的假 HOME 執行（`.regress-realhome` 列的例外），並在真 HOME 前後比對設定檔與 `~/.claude/projects`、`~/.moda`、`~/.ommd` 的新增路徑（可歸因於測試的新增 → 中止本輪＋triage，其餘只記 log）：Claude Code 設定（`~/.claude.json`、`~/.claude/settings*.json`）被改 → 只偵測不還原、中止本輪並寫 triage 單（恢復屬使用者決定），ommd 的 `~/.ommd/settings.json` 被改 → FAIL 並還原；`oh-my-moda/tests/acceptance/.regress-skip` 列的腳本記 SKIP（細節見 reference/scripts.md regress-acceptance.sh 列）。驗收腳本凡會寫使用者設定的指令（purge、config、plugin 等），一律在腳本內把 HOME 指到沙盒假 HOME。
   - **沙盒清理**：`scripts/boot-sandbox.sh` 每次建沙盒前以 `scripts/py/sandbox_gc.py --stamps-only --apply` 清理時間戳沙盒：最新 3 個（`SANDBOX_KEEP_MAX`）照一般保留時數，其餘閒置 2 小時（`SANDBOX_CAP_IDLE_H`）就刪，使用中者不刪（2026-12-27）。推進器規則 16 的 sandbox_gc 套用同一上限。
3. **PM 判定**（`handoff/ACCEPT-procedure-pm.md`）：PM 不重測，對照 REQ 核對 qa 證據（漏測、條件被放寬、證據不支持 ✅），在驗收檔末尾加「## PM 判定」與最後一行 `ACCEPTANCE PASS` 或 `ACCEPTANCE FAIL`。**判定版本行（2026-12-25 D-125-pump-verdict，新的 PASS 判定必填；FAIL 不套用版本閘）**：判定段內寫一行 `**判定版本：** <X.Y.Z-rc.N 或 vX.Y.Z>`（格式與 `handoff/ACCEPT-procedure-pm.md` 步驟 4 範本一致），例 `**判定版本：** v0.11.0-rc.2`（判定的是該 rc）或 `**判定版本：** v0.11.0`（判定的是該版本線）。推進器（`scripts/py/acc_stale.py verdict --stamp --root`）只在 PASS 對應目前部署時採用：目前部署＝主執行檔 `deployed.json`，或並行槽 `lines/v*/deployed.json`（經 `deploy_slots.slots` 驗證，與 deploy_contains 同一關卡；讀不到或驗證不過的槽不算相符）；任一相符即採用。rc 形式須等於其 semver，版本線形式 `vX.Y.Z` 只對應正式版 X.Y.Z（部署 semver 須恰為 `X.Y.Z`，rc 不採用；PR-805 review：避免 rc.1 的 PASS 套用到 rc.2）；值無法解析、缺部署紀錄 → 未判定（不推 PM 標 Done）；主執行檔不相符且無槽相符 → 未判定（與改前相同）。既有驗收檔不改：沒有判定版本行的舊判定，只在段標題列的部署 hash 與任一目前部署 hash（主或槽）相符時採用。PASS → 標 Done；FAIL → 標 Redo 並通知 lead 重新派工；證據不足 → 不判定，請 lead 安排 qa 補測。**未經 PM 判定不得標 Done。**
4. 推進器事實觸發（規則 6）：
   - 已部署但沒有驗收檔、或驗收已過期（`scripts/py/acc_stale.py`：驗收後有標題帶 ID 的程式碼 commit，或該任務 `<ID>-swe-…` 分支的 PR 合併比最後一輪 qa 實測新，即修正後重新部署；過期的舊 PASS／FAIL 不用於標 Done／Redo，2026-12-18）→ 收集成一批（最多 5 項），qa tab 不存在時以 `scripts/qa-start.sh ACCEPT-procedure-qa.md` 開 qa 實測，全部 commit 後自動關 tab。
   - 重驗時 qa 在原驗收檔末尾追加 `## 重驗` 段，PM 只判定最後一輪。
   - 派 qa 前核對部署內容（`scripts/py/deploy_contains.py`，2026-12-20）：任務在 main 的合併（含之後的修正合併）須全在 `deployed.json` hash 內（rc tag 的合併清單、祖先〔無清單時〕，或 release 線 cherry-pick〔短 sha、附註亦可〕，或 backport 登記檔已封存且在部署內的載具分支，例 D-062 帶 OMMD-UTF8-ERROR）；只改 scripts/、.claude/、docs/、handoff/、tasks/ 的合併免查。不在 → 不派 qa，推 lead 一次（6 小時冷卻）「<ID> 標 Deployed 但不在部署 <hash>」，由 lead 改回 In Progress 或排進下一個 rc。主執行檔不含、並行槽（`~/.local/state/oh-my-moda/lines/v<X.Y.Z>/deployed.json`）含 → Deployed 正確，不推 lead、不自動派 qa，推 PM 開寫明該槽執行檔絕對路徑的 qa 單（已有未結案的涵蓋單則不推；2026-12-23 DEPLOYED-PRECHECK-side-slot）。
   - 有驗收檔但沒有判定行 → 推 rel-pm（出版專用臨時 tab，2026-12-10）判定；已判定但 backlog 仍 Deployed → 推 rel-pm 標 Done／Redo（規則同 PM）。
   - 部署內容核對補充（2026-12-23 DEPLOYED-PRECHECK-acceptance-script：D-164、D-165 在 v0.10.0-rc.4／rc.5 被誤報不在部署）：只改 `oh-my-moda/tests/acceptance/`（qa 驗收腳本，不進執行檔）的合併或 commit 同樣免查，同一 commit 也改到產品程式（例 `crates/`）仍要查；main 上的 commit 與 release 線的 pick 同源（都 pick 同一個 task 分支 commit）也算在部署內，該 pick 被 revert 則不算。

**D. QA 獨立抽審（PPQA）**——swe 自審不具客觀性，以獨立抽審補足。
1. 每日 Done 稽核（`scripts/done-audit.sh`，核對 Done 任務的事實：main commit、報告、部署、驗收判定等）隨機抽 1 個 Done 任務（不重複），記在 `docs/coordination/qa-sample.log`（只由 done-audit.sh 寫入，其他角色不得追加；稽核結果只寫在 audit 檔），推進器規則 7 推 lead 執行 `handoff/QA-SAMPLE-procedure-lead.md`。
2. lead（非該任務產出者）逐條核對：REQ 驗收條件 ↔ 測試／QA 報告宣稱 ↔ 獨立證據（main 原始碼 `rg`、報告引用的測試函式確實存在且有斷言、`cargo test <名稱>` 真實輸出），寫 `docs/qa/audit/<TaskID>.md`（repo 根目錄的外層 docs/；內層 `oh-my-moda/docs/qa/` 禁止新增，REFAC-docs 批 0；讀取端兩層都找），最後一行 `AUDIT PASS` 或 `AUDIT FAIL`。此稽核紀錄是 lead 唯一可自行撰寫的檔案（§8.3 例外）。
3. AUDIT FAIL → lead 把該任務改為 Redo、請 PM 登錄並指派新 swe-N；同時在 `docs/coordination/incidents.md` 記錄（造假或漏測）。

## 6. 出版與部署
見 [release.md](release.md)（原 Git Worktree §6）。版本控管已停用（2026-12-25）：部署跟隨 main（release.md 首節）；main 部署後 lead 標 `Deployed`，接 §5 C 驗收。

## 7. Worktree 清理（`scripts/wt-cleanup.sh`）
- **遠端分支回收與自動執行**（使用者 2026-12-14：「要有自動機制去觸發處理。不是人工查」）：推進器規則 16（`scripts/py/pr_gc.py`）每小時一次刪 origin 上已 MERGED（head 在 origin/main）或 CLOSED 滿 24 小時（無 OPEN PR、head 未變、本機 worktree 乾淨且無 pane）的任務分支，同一每小時區塊接著 `scripts/py/disk_gc.py` 判斷是否執行 `wt-cleanup.sh --apply`（本節分類與每步重查即安全判斷；任一觸發即跑）：(a) 本輪有刪遠端分支；(b) 距上次執行 ≥ `WT_CLEAN_EVERY`（預設 6 小時，戳記 `.pump/wt-cleanup-at`）；(c) `oh-my-moda-wt` 所在檔案系統用量 ≥ `DISK_CLEAN_PCT`（預設 85%）。每次評估都記 patrol.log `[gc] DISK <pct>% wt-cleanup=<觸發|none>`，執行另記一行（觸發、前後用量、target-gc 與 wt-cleanup 各自的最後一行與釋出 GB）；推進器呼叫時清理在背景 worker 執行（`disk_gc.py --root R run`，同時最多一個）。wt-cleanup 之前先跑 `scripts/py/wt_target_gc.py --apply`：沒有 pane／行程 cwd 在其中、target 閒置 ≥ `TARGET_IDLE_H`（預設 2）小時的 worktree 只刪 `oh-my-moda/target`；磁碟 ≥ `DISK_CLEAN_PCT` 時不要求合入（target/ 可重建，未完成的工作只付重新編譯的代價），低於門檻另要求分支已合入 main 或 PR 已 MERGED／CLOSED、無 OPEN PR（不要求乾淨；受保護名稱、`*-swe-ommd`、符號連結 target 不碰；herdr／行程掃描失敗拒絕、每刪前重查；細節見 automation.md 規則 16）——補 MERGED／STALE 因未提交改動、未結交接單等被判 ACTIVE／KEEP 而 target/ 永遠留著的缺口（2026-12-20 根檔案系統再度 100%，coordinator 手動刪 45 個 target/ 釋出 155G）。2026-12-20 根因：pr_gc.py 把每小時區塊放在 `review_merge_denied` 之後，推進器在 coordinator-watch 的 herdr pane 內執行被拒，分支回收與 disk_gc 自 12-14／12-18 起從未執行且不留 log；pump.sh 改以 `env -u HERDR_PANE_ID -u HERDR_TAB_ID -u HERDR_ENV` 呼叫，被拒時記 `[gc] 遠端分支回收略過：<原因>`，磁碟清理不受此限。清理後仍 ≥ `DISK_ALERT_PCT`（預設 95%）→ 寫／覆寫 `handoff/DISK-full-coordinator.md`（df 數字＋前 10 大 worktree 的 `target/` 大小；每 `DISK_ALERT_EVERY` 6 小時最多一次），由規則 15 推 coordinator；自動化只做本節分類決定的刪除，不另刪任何東西。起因 2026-12-18：根檔案系統 100%（0 可用）、git 無法建分支，STALE 的 `target/` 原本從未自動清。pr_close.py 關閉 PR 不刪分支，由此回收；pr/* 只列出交 coordinator。根因：CLOSED 的 PR 原本沒有任何步驟刪分支；使用者在 GitHub 合併的 pr/* 經同步路徑收尾、不經 pr-land 合併流程裡的刪分支；pr_merge 合併後刪分支沒刪成（keep／fail）原本靜默，改記 patrol.log。
- 決定：使用者 2026-12-08「清理 worktree 也做」（`oh-my-moda-wt/` 各 worktree 各有 `target/`，磁碟用量大）。自動執行見上一點（推進器規則 16）；coordinator 手動處理時先跑 dry-run（預設、唯讀）審查分類，再 `--apply`。
- 分類（依序判定，每個 worktree 一個）：
  - **SKIP**：名稱不是 `^[A-Za-z0-9._-]+$`（含 `|`、空白、換行等）→ 一律不處理，只列出。
  - **KEEP**（不得碰）：`develop`、`release-v*`／`hotfix-v*`（release.sh）、`batch-*`（批次腳本）、`*-backport-v*`（backport-register.sh 登記、release.sh 合併）；HEAD 在 main 上但分支沒有自己的 commit 證據（剛派工尚未 commit）；未合入且最後修改 6～24 小時；可刪但沒有 `target/`。`*-swe-ommd` 不走本分類，見下方 SWEOMMD。
  - **ACTIVE**（不動）：herdr pane 或任何行程的 cwd 在其中；讀不到 cwd／exe 的同使用者行程（D-187：ommd 行程的 `/proc/<pid>/cwd`、`exe` 對同一使用者也會被拒）且證據（cmdline 路徑、ommd 自己的登記〔`scripts/py/ommd_active.py`〕、讀得到時的 environ PWD／TMPDIR、已讀到的連結、herdr pane cwd）落在該 worktree 內，或該行程為 ommd 而無證據、沒有登記（`target/` 下的開發版除外，只用 cmdline）或登記讀不到（涵蓋全部，不確定就不刪；`scripts/py/proc_guard.py`，/proc 不可列舉同樣涵蓋全部）；無證據的非 ommd 守護程序不涵蓋（避免系統程序使清理永久停擺）；證據是行程啟動時快照（PWD 之後 chdir 不更新），快照指向別處時可能漏掉實際 worktree（殘餘風險，見 proc_guard.py 檔頭；swe-ommd 另由 herdr pane cwd 保護）；有未提交改動、未追蹤檔或 gitignored 檔（`oh-my-moda/target`、cargo 產生的 `oh-my-moda/Cargo.lock`、python 的 `scripts/{py,tests}/__pycache__/` 除外〔2026-12-20：25 個 worktree 只因 `__pycache__` 被判 ACTIVE〕；git status 失敗也算）；分支本身有開著的 PR；分支在進行中的批次（`handoff/BATCH-<id>-platform.md` 而 main 沒有 `docs/batches/<id>.md`，或 `batch-<id>` PR 仍開著）；分支未合入且合併單對應本 worktree（待批次，§3；`*-swe-ommd` 試跑合併單不算）；verify-fail 未結（比分支最新 commit 新、之後沒有重交合併單、main 沒有該任務更新的批次合併；單內寫了別的 worktree／分支時不算本 worktree）；派工／fix／redo 單 `handoff/<TaskID>-swe*.md` 指向本 worktree 或分支、比分支最新 commit 新且 backlog 該任務不是 Done；最後修改 < 6 小時。
  - **MERGED**：分支 HEAD 是 main 的祖先、分支有自己的 commit 已進 main（branch reflog 有 commit 類紀錄，或 main 有 `Merge branch '<分支>'`）、乾淨、非 ACTIVE → `git worktree remove`（不加 --force）＋`git branch -d`。
  - **STALE**：未合入、乾淨、非 ACTIVE、最後修改 > 24 小時 → 只刪 `<worktree>/oh-my-moda/target`（保留原始碼與分支）。
  - **ORPHAN**：`oh-my-moda-wt/` 下的目錄不在 `git worktree list` → 只列出，交 coordinator 決定；git 標 prunable（目錄已不存在）且在 `oh-my-moda-wt/` 下 → `--apply` 以 `git worktree remove` 個別清登記（不用全域 `git worktree prune`）。
  - **SWEOMMD**（lead 2026-12-20，`handoff/SWE-OMMD-WT-CLEANUP-coordinator.md`；swe-ommd 只是試跑、成果不進系統）：`oh-my-moda-wt/*-swe-ommd`（git 有登記、非 prunable；prunable 與未登記目錄仍歸 ORPHAN）由 `scripts/py/wt_sweommd.py` 處理，輸出 `SWEOMMD <路徑> <分支> <大小> <動作> <理由>`，dry-run 倒數第二段為 `SWEOMMD-TOTAL keep= exempt= backup= remove= skip= freed=`，`--apply` 為 `SWEOMMD-DONE removed= backup= skipped=`（skipped>0 → 整體 PARTIAL、exit 1）。最多保留 3 個：
    - **KEEP**：swe-ommd tab（herdr tab label `swe-ommd`）任一 pane 的 cwd 在其中；其餘可清者中「最後修改」最新的 2 個。
    - **EXEMPT**（不清，不計入 3 個）：其他 herdr pane 或任何行程的 cwd 在其中；分支有開著的 PR。
    - **BACKUP**：其餘、有未提交改動／未追蹤檔或 HEAD 領先 main → 先備份到 `handoff/backup/swe-ommd/<名稱>/`（已有內容則 `<名稱>.<epoch>/`；gitignored）：`diff.patch`（`git diff --binary`）、`diff-cached.patch`、`untracked.txt`（清單）＋`untracked.tar`（內容，合計 > 100MB 不清）、`format-patch/`（`git format-patch main..HEAD`）、`meta.txt`；備份成功才 `git worktree remove --force`＋`git branch -D`。
    - **REMOVE**：其餘、乾淨且沒有自己的 commit → `git worktree remove`（不加 --force）＋`git branch -D`。
    - 分支名不是 `*-swe-ommd` 時只移除 worktree、保留分支（WARN）；`--apply` 每個動作前重查（pane／行程 cwd、PR、最後修改是否晚於保留門檻、改動狀態），變了就 SKIP；herdr（pane／tab list）或 gh 失敗拒絕 `--apply`。推進器規則 16 的自動 `--apply` 同樣套用本類別。
- 判準與 lib-roles.sh 一致（`batch_open`、`mr_wt`、`backlog_status`）；不直接 source（lib-roles.sh 寫死 ROOT、source 時會在真 repo 建目錄，無法用拋棄式 repo 測試）。
- 最後修改＝max（HEAD commit 時間、worktree reflog 最後一筆時間戳、`target/` 與 `.git` 以外檔案 mtime）；不用 reflog 檔 mtime（gc 會整批改寫）。
- 安全：herdr 或 gh 查詢失敗時拒絕 `--apply`；每個動作前重新收集事實並重跑完整分類，類別變了或查詢失敗就 SKIP；有 SKIP 時最後一行 `WT-CLEANUP PARTIAL`、exit 1；`target` 只接受嚴格的 `oh-my-moda-wt/<名稱>/oh-my-moda/target`（非符號連結、realpath 相同）。git-guard 不擋 `oh-my-moda-wt/` 一般 worktree 的 `worktree remove`，此腳本不需登記為腳本例外。
