**Task ID:** FLAKY-d226-repeated-swaps
**From:** triage（wD:pF8）
**To:** swe（名額到位時派 `swe-<n>`；`next_n swe` 取號；**排隊中**，swe 4/4 已滿，2026-12-24 21:23）
**優先序：** 中（不擋出版；擋無關 PR 的 CI，PR #793 run 51589535698）
**來源：** `/home/ubuntu/Workspace/oh-my-moda/handoff/FLAKY-d226-repeated-swaps-coordinator.md`

## 1. 判定（triage）

**歸屬：** 測試缺陷（競態），不是產品 D-226 缺陷；修法以測試為主。產品只在 §3 的證據指向時才改。

**依據（讀碼）：**

- `crates/oh-my-moda-cli/tests/d226_sandbox_links.rs:189-204` `repeated_swaps_never_reach_another_session`：背景迴圈是無上限的 `(while :; do …; done) &`，由 `hold` 的 `sh ../hold` 啟動；`hold` 腳本在 `work/done` 出現後結束，**沒有 `wait`，也沒有停止迴圈**。迴圈的存活只靠沙箱 1 號行程結束時核心殺光命名空間。
- `finish()` 只寫 `done` 並等 ommd 結束；斷言 `!registry(&env).exists()`（第 203 行，即失敗行）依賴 ommd 端的還原全部成功且 `release` 走到底。
- 產品端收尾（`agent/src/tool/sandbox/bwrap.rs:221-258` `close`）：`exited == false`（`Process::Unknown`，或 5 秒內 `has_exited` 逾時）→ `abandon`，登記留著；還原失敗（`restore.rs` 回 Err，例如 `set_aside` 的 rename 撞上迴圈的 `rm`）→ `disown`，登記也留著。兩條路徑都會讓第 203 行失敗，而且兩者都不是測試期望的「還原完成」。
- D-197（commit 94fe643dd，D-233）已把 sa093 的背景寫入迴圈改為「有次數上限」，理由是測試不得留下孤兒行程並提高抓到清理競爭的機率。d226 這支沒有同樣處理。

**未證實的部分：** 尚未在本機實跑失敗（見 §2）。目前能確定的是：測試的成功條件建立在「背景迴圈已停止、換過的連結已還原」之上，但測試本身沒有保證這一點，屬測試設計缺口。

## 2. 工作項目（依序，缺一不可）

1. **重現（先做，不改碼）**：在本 worktree 以 `cargo test -p oh-my-moda-cli --test d226_sandbox_links repeated_swaps_never_reach_another_session` 連跑 **20 次**，每次記錄 `EXIT`、失敗行與 stderr 的 `sandbox：` 警告。貼真實輸出（不要只寫結論）。
   - cargo 同時最多 2 個（AGENTS）；機器 load 約 26–28，**不得平行跑多個 cargo**，一次一個。
   - 若 20 次全過，改跑到 50 次；仍全過才算偶發率低於 2%，記錄於本單 Reply 的「偶發率」欄。
2. **定位分支**：若重現，依失敗時的 stderr 判斷是哪一條：
   - (a) `無法還原符號連結`（`release` 的 Err）→ 產品還原在迴圈殘留狀態下失敗（`restore.rs` 的 `set_aside`／`read_link` 路徑）。
   - (b) 無 warning、登記仍在 → `exited == false`（`has_exited` 逾時或 `Process::Unknown`）。
   - 把判定寫進本單 Reply。**不要**為了讓測試過而加 `#[ignore]`、拉長 sleep 或刪掉斷言（coordinator 單 §3 禁止）。
3. **修法（依 §2 結果二擇一；不得兩者都改）**：
   - **預設（測試端）**：迴圈改為「以 `done` 停止」且 `hold` 腳本在結束前 `wait` 背景行程，確保沙箱退出前迴圈已停止、連結已穩定。例：`hold` 的 swap 改為 `(while [ ! -e ../done ]; do …; done) &`，腳本尾端加 `wait`（注意 `hold` 的 cwd 是 `work/`，`done` 在 `work/done`，路徑以實際 cwd 核對）。保留「會話執行期間持續換連結」的意圖（迴圈要活到 `finish()` 才停）。修後須確認 4 個 `session()` 仍在換連結期間執行（可在測試中加斷言 `work/go` 存在、迴圈仍在跑，不得因迴圈太快結束而失去覆蓋）。
   - **若 §2(a) 指向產品**：另開 D-226 修正單（`D-226-…-swe` 或 `FLAKY-…` 的 `-verify-fail`），**本單不改產品碼**，回報 triage 另派。
4. **驗證**：
   - 修後同測試連跑 **50 次**全過，貼真實輸出。
   - `cargo test -p oh-my-moda-cli --test d226_sandbox_links` 全檔通過（含 `a_session_started_in_the_window_ignores_the_swap`、`a_swap_changes_neither_hooks_nor_disable_all_hooks`、`replaced_settings_links_are_restored_and_leave_nothing_behind`、`allow_write_links_do_not_widen_the_next_session`）。
   - `python3 -I scripts/py/module_lint.py` 無新違規（只改 test 檔，應無影響，仍要跑）。
5. **交付**：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open FLAKY-d226-repeated-swaps`（不手寫合併單、不直接執行 gh）。PR 說明首行不需「純搬移」；結尾 `🤖 Generated with [Claude Code](https://claude.com/claude-code)`。commit 結尾 `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`；不得 inline `-c user.name/email`。

## 3. 限制

- **不得** `#[ignore]`、不得刪斷言、不得改 `sandbox_problem()` 的跳過條件來讓測試跳過。
- **不得**讀取或印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。
- 測試只需要 bwrap 與 socat（本機皆有：`/usr/bin/bwrap`、`/usr/bin/socat`）；若沙箱不可用，測試會印 `SKIPPED`，**不得視為通過**，須在 Reply 註明。
- 範圍只限 `crates/oh-my-moda-cli/tests/d226_sandbox_links.rs`（與必要的 `sa314_support` 測試輔助）。

## 4. 不需做

- 不改 `coordinator` 的 PR（#793）；該 PR 的 CI 重跑由 coordinator 處理。

## Reply

（待派出。目前 swe 名額 4/4 已滿，排隊中；名額一空，triage 以 `next_n swe` 開 worktree `FLAKY-d226-repeated-swaps-swe-<n>`（從 main 建立，`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b FLAKY-d226-repeated-swaps-swe-<n> /home/ubuntu/Workspace/oh-my-moda-wt/FLAKY-d226-repeated-swaps-swe-<n> main`）後送出本單。）

### lead 優先序裁決（2026-12-26）
- **優先度提高：** main CI 紅燈 `fcde94c9b`（run 51801453421，failure）失敗測試即為 `d226_sandbox_links::repeated_swaps_never_reach_another_session`，紅燈擋所有 PR。本單改為**名額空出後第一個派出**，排在 D-286、D-114 Redo、SA-383 之前。
- **不另開 verify-fail**（依 triage 指示，避免重複派工）。
- **目前狀態：** 名額 4/4，本單尚未派出，需使用者釋放一格 swe 分頁。
- **Done：** 排程提升為第一順位；待名額。

### 完工裁決（lead，2026-12-26）：PR #838 等 CI，不另派
- **核對：** `gh pr view 838` → OPEN，head `FLAKY-d226-repeated-swaps-swe-20262446`，`mergeStateStatus` UNSTABLE，checks 進行中（run `51840020134`）。
- **d114 失敗：** 歸因已確定。swe 基底 `8635de51a` 早於 D-286 合入（`cf294370a`），`d114_git_matrix` 的 PTY 逾時是 D-286 已修的既有問題。不屬本 PR，不在本 PR 修。
- **stdin_gate 負載 flake：** 新出現的一項，無法由 lead 判定是否與本變更有關。以 CI 為最終判定；若 CI 失敗在 stdin_gate，swe 在同分支補測並於 PR 說明，不擴大範圍。
- **本單裁決：** (1) 修法範圍（僅 `d226_sandbox_links.rs`，迴圈停止條件與 hold wait）通過；(2) 重現 1/50 → 50/50 的數據通過；(3) 等 CI 結果，CI 綠即可由 pr-merge 流程合併，lead 不合併。
- **Done：** 裁決完成，等 PR #838 CI。

### 合併裁決（lead，2026-12-26）：不授權直接合併，重跑 CI
- **核對：** `gh pr view 838` → OPEN，head `f62b1251a`，mergeStateStatus UNKNOWN。CI run `51840020134` 的基準 `ee7dbaf87` 之後，main 合入 #806 與 #825 等產品碼，共 17 個 `oh-my-moda/crates` 檔（`git diff --stat ee7dbaf87 main`）。
- **裁決：不授權直接合併。** 與 #825 同一判準：CI 基準已不反映 main，需以含新 main 的分支重跑。本 PR 只改 `d226_sandbox_links.rs`，但合併後實際運行的是含新產品碼的 main，故仍需重跑。
- **執行方式：** 由 platform 更新分支（`git merge main`，不 rebase、不 force），推送後 CI 以新 merge ref 重跑；綠燈後由 pr-merge 流程合併。swe-20262446 分頁已不在，lead 不另派。
- **程序：** 本次 platform 先停下等裁決，符合規定；#825 的偏差不再重演。
- **Done：** 不授權直接合併；待 platform 更新分支、CI 綠後由 pr-merge 合併。
