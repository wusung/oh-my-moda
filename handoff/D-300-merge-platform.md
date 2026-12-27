**Task ID:** D-300
**PR:** #899 https://github.com/wusung/oh-my-moda/pull/899
**分支：** D-300-swe-20262523
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-300-swe-20262523
**Head：** cc4374b9b16ca8dcd4c640db29b4274faec13fad
**標題：** D-300: 修正 stdin_gate 高負載吞鍵缺陷
**開立：** task_pr.py 2026-12-27 13:33:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID: D-300

**分支：** D-300-swe-20262523
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-300-swe-20262523
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-300-swe-20262523.md

**git log --oneline main..HEAD：**
cc4374b9b fix: D-300 修正 stdin_gate 高負載吞鍵缺陷

**改了哪些檔與原因：**

1. `oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate/menu.rs` — ask_menu 先畫無游標選單，清完先前按鍵才顯示游標並接受回答；修正高負載下兩步之間送達的回答被當草稿丟棄的缺陷。
2. `oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/menu.rs` — View.cursor 改為 View.shown: Shown；提示列：Opening→空白（版面不跳動）、Drafting→HINT_DRAFTING、Cursor→HINT；新增 cursor() helper。
3. `oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/menu/tests.rs` — 併入 Opening 斷言。
4. `oh-my-moda/crates/oh-my-moda-cli/tests/d149_prompt_typeahead.rs` — wait_ask Bar 分支等待條件改為含游標的 "❯ 1. Yes"。
5. `oh-my-moda/crates/oh-my-moda-cli/tests/d217_support/mod.rs` — wait_menu 改為等待 "❯ 1. Yes" 或 "Send or clear your message"。
6. `oh-my-moda/crates/oh-my-moda-cli/tests/sa355_approval_menu.rs` — 新增 press(term, key) 等游標移動再返回；keys_that_approve 與 no_and_escape_interrupt_the_turn 改用 press；file_changes_name_the_file 等待 "❯ 1. Yes"。
7. `oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate/tests/terminal.rs` — 新增 approval_menu 子模組與 scenario。
8. `oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate/tests/terminal/approval_menu.rs` — 新建：在畫出選單的 draw 回呼內送鍵，20 種組合，結果與負載無關。
9. `docs/notes/swe/D-300.md` — 新建 D-300 swe 筆記（結果、根因、教訓）。

**驗收條件：**
- 負載約 34 下（含與不含 D-225 兩版）d149 與 sa355 各跑 14 次皆通過。
- d149（含 D-225）：pass=14 fail=0；sa355（含 D-225）：pass=14 fail=0。
- d149（不含 D-225，對照 worktree）：pass=14 fail=0；sa355（不含 D-225）：pass=14 fail=0。
- 30 秒 STEP 上限未放寬；等待條件改為等畫面可操作（游標或草稿提示）。
- 本機 cargo check --workspace--tests 通過；cargo test --workspace --no-fail-fast 完成（4 個與 D-300 無關的 target 失敗，TEST_EXIT=101）。
- module_lint 通過（MODULE-LINT OK 1107）。
- Commit：cc4374b9b（只加 9 指定檔案，不 git add ./-A/-u，不 -c user.name）。

**本質：** 產品在忙碌時吞鍵（使用者可見缺陷），非測試時序問題。修正根因：畫面顯示可操作的時間點必須晚於最後一次丟棄輸入。

**已合入：** PR #899 ac860ccca21d7087bf42e85e27e72e46f74f44cd（pr_merge.py）
