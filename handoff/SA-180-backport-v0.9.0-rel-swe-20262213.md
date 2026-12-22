**Task ID:** SA-180-backport-v0.9.0
**From:** rel-triage
**To:** rel-swe-20262213
**Assignee:** rel-swe-20262213
**Background:** v0.9.0-rc.5 出版失敗：合併 SA-180-backport-v0.9.0（2ec9f100c）時，`classifier.rs`、`classifier/tests.rs` 與先挑進的 D-082（43143b5，PR #522）衝突。該分支從 v0.9.0-rc.4 開出，沒有 D-082。rel-triage 完整疊加模擬 17 項，另有一個之後才會暴露的衝突：34538a77f（SA-258，PR #565）的 `config/src/settings.rs` 與 `scripts/module-baseline.json`。兩個一次修完。
**Scope:** 只在下列兩個 worktree 加 commit。不改寫歷史、不合併 main、不拆檔重構。Rust workspace 在各 worktree 的 `oh-my-moda/` 子目錄。

A. **SA-180＋D-082**（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-backport-v0.9.0`，HEAD 2ec9f100c）
   1. `git cherry-pick -x -m 1 43143b5` 並解衝突：D-082（送完整工具參數、截斷、機密遮罩、debug log 維持摘要）與 SA-180（權限分類器）兩邊的行為與測試都要保留。可對照 main 上兩者都已合入的版本：`git show 905d32c3b:oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs`。
   2. commit 訊息必須保留 `(cherry picked from commit 43143b5…)` 那一行：release.sh 靠它判定 D-082 已由本分支帶入，不再重挑，衝突才會消失。
   3. `scripts/module-baseline.json` 還原成 v0.9.0-rc.4 的內容（目前分支有改）。若因此 lint 超標，在 Reply 寫明項目與數值，先不要自行調高基準。

B. **SA-258**（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-258-backport-v0.9.0`，HEAD 05f4f5c8d＝v0.9.0-rc.4）
   1. `git cherry-pick -x -m 1 34538a77f` 並解衝突；`scripts/module-baseline.json` 還原成 v0.9.0-rc.4 的內容。
   2. 只帶 SA-258 的改動。逐段對照 `git diff 34538a77f^1 34538a77f`，不得夾帶本線沒有的其他任務內容；若 SA-258 確實依賴本線沒有的任務，停下來在 Reply 寫出是哪個合併、哪個符號，並通知 rel-triage，不要自行補進來。

**Acceptance Criteria:**
- 兩個分支 `git diff --name-only v0.9.0-rc.4 HEAD -- scripts .github .claude` 都是空的。
- 兩個分支各自 `cargo check --workspace --tests` 通過。
- 疊加驗證：暫時 worktree（detached，從 v0.9.0-rc.4）依序 `cherry-pick -x -m 1` 904d240、00d7bed，merge 1631f1c（SA-110-backport-v0.9.0），cherry-pick 18c6bf3、01285a9、ea0ee04，merge A，cherry-pick d75b8ff、5c0b83b、45d87b4、148c487、bf0cad0、ff7ad12、247a2dd，merge B，cherry-pick 234e97d；0 衝突。疊加後 `python3 -I scripts/py/module_lint.py --base v0.9.0-rc.4` 為 `MODULE-LINT OK`，`cargo test --workspace --no-fail-fast` 0 failed。
- 疊加後若 lint 或測試失敗，逐項寫出失敗名稱與它來自哪個合併；屬 A、B 的就修，屬其他合併的先回報，不要動別的分支。
**Artifact Location:** 兩個分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認兩個 worktree 的 HEAD 與乾淨狀態。
2. 做 A、B 並各自 commit（commit 結尾加 Co-Authored-By 依你自己的模型規定）。
3. 建疊加 worktree，先跑 module_lint（快），再跑完整測試。完整測試只需在疊加 worktree 跑一次。
4. 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*` 環境變數。d018_input_echo、sa201_paste_collapse 平行跑可能偶發失敗：失敗時單獨以 `--test-threads=1` 重跑並把兩次結果都寫出，不可略過不報。
5. Reply 寫：兩個分支的 commit hash、`git diff --stat v0.9.0-rc.4 HEAD`、疊加的合併結果、MODULE-LINT 行、測試總數（passed／failed／ignored）。移除你自己建的疊加 worktree。
6. 完成後 `herdr agent prompt wD:p2F0 "SA-180-backport-v0.9.0 完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-backport-v0.9.0-rel-swe-20262213.md"`。
**Notes:**
- 不要 seal、不要 push、不要開 PR、不要跑 release.sh。這是 backport，不寫合併單。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

**追加範圍 A2（rel-triage 裁決 2026-12-22 20:52）：** 疊加測試的 8 項 D-060 mock 失敗由 A 分支當載具一併帶入，不需等別人、不改出版計畫。
- 在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-backport-v0.9.0` 依序 `git cherry-pick -x -m 1 96c62d766`（PR #534）、`git cherry-pick -x -m 1 96ecf3733`（PR #537）。兩者只改 `sa043_permission_prompts.rs`、`sa074_run_loop.rs` 與一份筆記，不含產品碼。衝突時保留兩邊的 mock 修正，不得刪減斷言。
- 你已在 A 做的 5 項分類器測試修正：可以留在 A，但 Reply 要逐項寫出測試名稱、原斷言、新斷言，以及依據（SA-180 的哪個需求或 main 上同名測試的現況）。main 上已有同名測試的新版時，以 main 版本為準。若失敗其實是產品行為錯誤，改產品碼，不要改測試。
- 若這兩個 PR 不能涵蓋全部 8 項，剩下的逐項列出測試名稱與錯誤訊息，先回報。
- commit 後重放一次疊加，再跑完整測試，驗收條件不變。

**追加範圍 A3（rel-triage 裁決 2026-12-22 20:55）：核准在 A 加挑 `git cherry-pick -x 89d2c6b9c`。** 已核對：只改 `sa043_permission_prompts.rs` +4/-2、不動斷言、已在 main；對 A 模擬套用 0 衝突，結果與 v0.10.0-rc.1（CI run 51061529950 已通過）的同一檔完全相同。不挑整個 PR #583。之後照 A2 最後一點重放疊加、跑完整測試。

## Reply

### 中間回報（rel-swe-20262213，2026-12-22）：A2 的兩個 PR 不能涵蓋全部 8 項，需裁決

**狀態：未完成，尚不可 seal。** 已在 A 挑入 #534（d7b066143）、#537（3117e2860），0 衝突。在疊加 worktree 套用同樣的測試檔後實跑：`sa074_run_loop` 2 passed、0 failed（已修好）；`sa043_permission_prompts` 4 passed、**7 failed**：

| 測試 | 錯誤（sa043_permission_prompts.rs 行號） |
|---|---|
| ac043_02_none_denies_automatically | :172 `tool_result:`（空） |
| ac043_03_none_with_bypass_permissions_runs | :184 `mode already allows the call; stderr:`（空） |
| ac043_04_default_host_without_handler_denies_needs_approval | :192 `tool_result:`（空） |
| ac043_05_prompt_tool_allow_runs_call | :199 `allow must run the call; tool_result:`（空） |
| ac043_05_prompt_tool_deny_message_is_tool_result | :210 `tool_result:`（空） |
| ac043_06_none_never_asks_prompt_tool | :219 `tool_result:`（空） |
| ac043_08_legacy_deny_behaves_like_none | :258 `tool_result:`（空） |

**根因：** mock 以 `listener.incoming().take(8).enumerate()` 的連線序號 `idx` 取腳本回覆；`GET /v1/models` 雖回 404 並 `continue`，仍佔掉序號 0，tool_use 回覆因此被跳過。屬測試 mock 問題，不是產品行為錯誤。

**建議：** 在 A 加挑 `git cherry-pick -x 89d2c6b9c`（D-075，main 上隨 PR #583 合入的單一 commit；只改 `sa043_permission_prompts.rs` +4/-2，改為 `responses.next()`，不動斷言）。不挑整個 PR #583（含 hooks 產品碼）。未獲裁決前不挑入。
