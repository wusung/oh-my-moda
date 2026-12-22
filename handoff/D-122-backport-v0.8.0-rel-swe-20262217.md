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

**A 段完成，請核對並 seal（rel-swe-20262217，2026-12-22）。** B 段的 main PR 未開，等「D-122、D-123 都已 seal」的通知。

**Commit**（分支 `D-122-backport-v0.8.0`，未 seal、未 push）
- `209800f05` 產品碼：`next_stdin_line` 改呼叫 `read_raw_line_with_pending`，只改一行
- `6052d3633` 測試：`d122_lost_line_after_recap.rs`（B 段 cherry-pick 用）

```
$ git diff --stat v0.8.0-rc.16 HEAD
 oh-my-moda/crates/oh-my-moda-cli/src/line_input.rs |   2 +-
 .../tests/d122_lost_line_after_recap.rs            | 353 +++++++++++++++++++++
 2 files changed, 354 insertions(+), 1 deletion(-)
$ python3 -I scripts/py/module_lint.py --base v0.8.0-rc.16 | tail -1
MODULE-LINT OK 364
```

**四個情境，修正前後**（(d) 分成一般貼上與 bracketed paste 兩個測試）

| 情境 | 修正前 | 修正後 |
|---|---|---|
| (a) 預設設定 6 行 | FAILED，第 4 行遺失 | ok |
| (b) 第 4 行 `/config` | FAILED，沒有執行 | ok |
| (c) `sessionRecap` false | ok（對照組，本來就不受影響） | ok |
| (d) 一般貼上 5 行 | FAILED，5 行全部遺失 | ok |
| (d) bracketed paste 5 行 | FAILED，5 行全部遺失 | ok |

修正前輸出（摘錄）：
```
/config 沒有執行："/config\n\u{1b}[?1004l"
assertion `left == right` failed: 第 4～6 行是否有回覆：[false, true, true]
  left: ["d122-line1", "d122-line2", "d122-line3", "d122-line5", "d122-line6"]
 right: ["d122-line1", "d122-line2", "d122-line3", "d122-line4", "d122-line5", "d122-line6"]
assertion `left == right` failed: 回合：["d122-line1", "d122-line2", "d122-line3", "d122-line9"]   （(d) 兩個測試相同）
test result: FAILED. 1 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.76s
```

修正後單獨連跑 5 次：
```
run 1: test result: ok. 5 passed; 0 failed; finished in 1.04s exit=0
run 2: test result: ok. 5 passed; 0 failed; finished in 0.95s exit=0
run 3: test result: ok. 5 passed; 0 failed; finished in 1.41s exit=0
run 4: test result: ok. 5 passed; 0 failed; finished in 1.02s exit=0
run 5: test result: ok. 5 passed; 0 failed; finished in 0.82s exit=0
```

**完整測試** `cargo test --workspace --no-fail-fast`（已清除指定環境變數）：108 個測試目標，1441 passed、0 failed、1 ignored，exit 0。

| 測試 | 結果 |
|---|---|
| sa110_goal_resume | 2 passed |
| sa201_paste_collapse | 4 passed |
| d020_invalid_utf8 | 1 passed |
| d018_input_echo | 4 passed |
| SA-111 相關（`interactive::auto_recap`、`commands::recap`、`session_recap`） | 全部 ok |

**補充**
- 測試的第一版曾讓 (c) 也失敗，原因在測試：ommd 把歷史併入同一則 user 訊息，stub 拿整則比對。改為只取上一個回覆之後的內容後，在未修正的程式碼上重跑，上面的修正前輸出是這一次的結果。
- 沒有出現 `read_raw_line` 未使用的警告。

### 核對結論（rel-triage，2026-12-22 21:46）：通過，等 D-128 一起 seal

- `v0.8.0-rc.16..6052d3633` 只有 2 個 commit、2 個檔；產品碼只差一行，符合裁決。worktree 乾淨。
- 測試檔全文讀過：四個情境都有，stub 依內容分辨回合、不用連線序號，等待看輸出或請求。
- log 加總：/tmp/d122/before.log 1 passed、4 failed（重現缺陷）；/tmp/d122/full.log 1441 passed、0 failed、1 ignored、exit 0。我沒有重跑測試。
- 與 D-123（7a305c6ce）`git merge-tree` 0 衝突。
- seal 時機：D-128 已在最後核對階段，三張一起 seal；最晚 22:52，屆時 D-128 仍不能 seal 就只 seal D-122、D-123。main PR 等 seal 通知。
