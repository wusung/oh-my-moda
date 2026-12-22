**Task ID:** D-122-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262217
**Assignee:** rel-swe-20262217
**Background:** 擋 v0.8.0 正式版，最高優先。v0.8.0-rc.16 互動模式在預設設定下，滿 3 回合後使用者的下一行輸入會消失。根因（lead、PM、rel-triage 都已核對原始碼）：`interactive/auto_recap.rs:228`、`:257`（SA-111，#535）把讀到的內容放進 `stdin_gate` pending，但 `line_input.rs:100` 的 `next_stdin_line` 呼叫 `read_raw_line`，不取 pending。main 呼叫的是 `read_raw_line_with_pending`，該函式已在 rc.16（`line_input.rs:34`）；兩邊的 `line_input.rs` 只差這一行。
**裁決來源:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-122-backport-v0.8.0-lead-rel-triage.md（修，不排除 #535，不帶入 #480 的其他內容）
**Scope:**

A. **本線修正**（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-122-backport-v0.8.0`，HEAD e624086e2＝v0.8.0-rc.16；Rust workspace 在其 `oh-my-moda/` 子目錄）
   1. 先寫測試 `oh-my-moda/crates/oh-my-moda-cli/tests/d122_lost_line_after_recap.rs`（PTY、本機 stub、隔離 HOME），情境：
      - (a) 預設設定逐行送 6 行，stub 依序收到全部 6 行，各一次。
      - (b) 第 4 行送 `/config` 會執行。
      - (c) `sessionRecap` 為 false 時 (a) 同樣成立。
      - (d) 第 3 回合後一次貼上多行：不遺失、不重複、順序不變。
      stub 不可用連線序號取腳本回覆（`GET /v1/models` 會佔掉序號），也要能分辨 recap 請求與使用者回合。等待一律看輸出或 stub 收到的請求，不用固定 sleep 當同步條件。PTY 取從端名稱用 `ptsname_r`，不用 `ptsname`。
   2. 未修正時先跑一次，保留失敗輸出：(a)、(b) 必須失敗，否則測試沒有重現問題。
   3. 產品碼只改一處：`next_stdin_line` 改呼叫 `read_raw_line_with_pending`。若產生未使用警告，寫進 Reply，不要自行處理。
   4. 再跑一次，保留通過輸出；此測試檔連跑 5 次，貼每次結果，確認不是偶發通過。
   5. (d) 若仍失敗：用 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`（0.9.0-rc.4）確認是否相同，寫進 Reply 並通知 rel-triage，停在這裡，不擴大範圍。
   6. commit（產品碼與測試分成兩個 commit，測試獨立一個，B 要用）。

B. **main 補測試**（**2026-12-22 21:10 更正：等 rel-triage 通知「D-122、D-123 都已 seal」後才開 PR**；可先在本機準備與測試，但不要執行 task_pr.py open。原因：main PR 若先合入，release.sh 會挑它單獨出一個不含修正的 rc.17。本條取代 Steps 3 的「不必等回覆，接著做 B」）
   1. `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b RELEASE-v0.8.0-d122-test /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d122-test main`
   2. 在該 worktree `git cherry-pick -x <A 的測試 commit>`。只加測試，不改產品碼（main 已有那一行）。
   3. 跑該測試檔，通過後在該 worktree 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open RELEASE-v0.8.0-d122-test --title "D-122: 補互動輸入遺失一行的回歸測試" --body-file -`，把 PR 編號寫進 Reply。在 main 上失敗時不要改產品碼，先回報。

**Acceptance Criteria:**
- A：`git diff --name-only v0.8.0-rc.16 HEAD` 只有 `line_input.rs` 與新測試檔；`line_input.rs` 只差一行。
- A：四個情境修正前後的輸出齊全；`python3 -I scripts/py/module_lint.py --base v0.8.0-rc.16` 為 `MODULE-LINT OK`。
- A：`cargo test --workspace --no-fail-fast` 0 failed，並另列 sa110_goal_resume、sa201_paste_collapse、d020_invalid_utf8、d018_input_echo 與 SA-111（auto_recap）相關測試的結果。
- B：main PR 已開。
**Artifact Location:** 兩個分支的 commit、main PR；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認 A worktree 的 HEAD 與乾淨狀態。
2. 依 A 執行。完整測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*` 環境變數；d018_input_echo、sa201_paste_collapse 若失敗，單獨以 `--test-threads=1` 重跑並把兩次結果都寫出。
3. A 完成：Reply 寫 commit hash、diff stat、修正前後輸出、測試總數，然後 `herdr agent prompt wD:p2F0 "D-122-backport-v0.8.0 本線修正完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/D-122-backport-v0.8.0-rel-swe-20262217.md"`。不必等回覆，接著做 B。
**Notes:**
- A 分支不要 seal、不要 push、不要開 PR；推進器若催你替 backport 分支開 task PR，忽略（已知缺陷）。不要跑 release.sh。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。
- qa 重現紀錄可參考 /home/ubuntu/Workspace/ommd-sandbox/20261222-205633-rc16-lostline。

## Reply
