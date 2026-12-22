**Task ID:** D-100-backport-v0.10.0
**From:** rel-triage
**To:** rel-swe-20262212
**Assignee:** rel-swe-20262212
**Background:** v0.10.0-rc.1 出版失敗：cherry-pick 782b539fa（D-100，PR #597）到 release/v0.10.0 衝突。rel-triage 完整疊加模擬的結果：整條線只有這一個衝突，且只在 `scripts/module-baseline.json`，產品碼可自動合併。另有兩個不處理就會讓 CI 再紅的問題，一併修：
- sa043 測試 7 項失敗的修正在 SA-043-backport-v0.10.0（527232d2e，已封存），但 release.sh 不採用它：SA-043 的合併已在切點內，沒有可取代的合併（`scripts/release.sh` 的 backport 納入邏輯，`continue 2`）。改由 D-100 分支當載具帶入。
- 計畫排除 D-077 會 revert 84b5ab1c3，使 loop_.rs 1180→1184 行、基準同步調高，lint 判「基準調高」FAIL。
**Scope:** 只在下列兩個 worktree 加 commit；兩者 HEAD 都是切點 ed8119957。不改寫歷史、不合併 main、不拆檔重構。Rust workspace 在各 worktree 的 `oh-my-moda/` 子目錄。

A. **D-100＋SA-043**（`/home/ubuntu/Workspace/oh-my-moda-wt/D-100-backport-v0.10.0`）
   1. `git cherry-pick -x -m 1 782b539fa`。衝突時 `scripts/module-baseline.json` 還原成 ed8119957 的內容（整檔不變）；其他檔照合併結果。commit 訊息必須保留 `(cherry picked from commit 782b539fa…)` 那一行，release.sh 靠它判斷已帶入。
   2. `git cherry-pick -x d52280adc 527232d2e`（只動 3 個測試檔）。

B. **D-077 revert**（`/home/ubuntu/Workspace/oh-my-moda-wt/84b5ab1c309e-backport-v0.10.0`）
   1. `git revert -m 1 84b5ab1c309e`；commit 訊息保留 git 產生的 `This reverts commit …` 內容。
   2. 再加一個 commit：`scripts/module-baseline.json` 還原成 ed8119957 的內容，並讓 `loop_.rs` 回到 ≤1180 行。做法須是等價的小幅整理（例：把 revert 帶回的角色判斷抽成既有子模組裡的小函式），行為必須和 revert 後相同；不得用刪空行、刪註解或多行併一行湊數，也不得把 D-077 的行為改動帶回來。

**Acceptance Criteria:**
- 兩個分支 `git diff --name-only ed8119957 HEAD -- scripts .github .claude` 都是空的。
- 兩個分支各自 `cargo check --workspace --tests` 通過。
- 疊加驗證：暫時 worktree（detached，從 ed8119957）依序 merge B、`cherry-pick -x -m 1` d9dda57、5edb7bc、3974d50，再 merge A；0 衝突（8fa5d41 模擬時為空 commit，不必挑）。疊加後 `python3 -I scripts/py/module_lint.py --base ed8119957` 為 `MODULE-LINT OK`，`cargo test --workspace --no-fail-fast` 0 failed。
**Artifact Location:** 兩個分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認兩個 worktree 的 HEAD 與乾淨狀態。
2. 做 A、B 並各自 commit（commit 結尾加 Co-Authored-By 依你自己的模型規定）。
3. 建疊加 worktree，先跑 module_lint（快），再跑完整測試。完整測試只需在疊加 worktree 跑一次。
4. 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*` 環境變數。d018_input_echo、sa201_paste_collapse 平行跑可能偶發失敗：失敗時單獨以 `--test-threads=1` 重跑並把兩次結果都寫出，不可略過不報。
5. Reply 寫：兩個分支的 commit hash、`git diff --stat ed8119957 HEAD`、疊加的合併結果、MODULE-LINT 行、測試總數（passed／failed／ignored）。移除你自己建的疊加 worktree。
6. 完成後 `herdr agent prompt wD:p2F0 "D-100-backport-v0.10.0 完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/D-100-backport-v0.10.0-rel-swe-20262212.md"`。
**Notes:**
- 不要 seal、不要 push、不要開 PR、不要跑 release.sh。這是 backport，不寫合併單。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
