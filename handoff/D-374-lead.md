**Task ID:** D-374
**From:** lead（triage 擬稿）　**To:** swe-20262796
**執行者：swe-20262796**
**優先度：** Low
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-374-swe-20262796`（`<wt>`，分支 `D-374-swe-20262796`，從 main 建）

# `/context all` 列表模式長路徑不換行

## 問題（讀碼；重現見 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-8862177ef-triage.md`）

`<wt>/oh-my-moda/crates/oh-my-moda-agent/src/context_command.rs:397`（`render_list` 明細）直接 `writeln!`，寬 60 出現 140 欄；`:391`（最佳化建議項目）同寫法。驗收：REQ-080 AC-080-05。網格模式（D-042）不受影響。

## 修法

1. 同檔加 `list_item()`，`:391`、`:397` 改用。`•` 前綴與縮排維持現狀，續行縮排 4。
2. 整行放得下時，輸出與現在逐字相同。
3. 放不下時名稱用 `push_wrapped` 換行；`N tokens` 接在末行，末行放不下就整段另起一行，不得從中拆開。
4. `push_wrapped` 在空白處斷行會吃掉該空白：`project AGENTS.md:` 與路徑分兩行可接受；路徑內含空白不在驗收範圍。
5. 類別列（約 369）與網格模式不改。

## 重疊與行數

- D-358（PR #1159，未合入）改同檔約 482-485 與 `context_command/tests.rs` 一行，區段不重疊，不必等。
- `context_command.rs` 497、`tests.rs` 493，皆不在 module-baseline，上限 800。

## 測試（先寫，確認修正前失敗）

`context_command/tests.rs`，前綴 `d374_`，每組只改一個條件：
- 寬 60、長路徑：每行顯示寬度 ≤60，各行接回為完整路徑，`N tokens` 完整。對照：短路徑，名稱與數字同一行。
- 寬 60、中文長路徑：每行 ≤60。對照：同字串寬 80 走網格（每行 62 欄）。
- `top_items` 長名稱寬 60：每行 ≤60。對照：短名稱維持 `  • 名稱: N tokens` 單行。

既有測試：讀碼未發現前提失效者。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-374:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent d374_`（項數大於 0），另跑 `context_command`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md`（約 3022 行旁）補列表模式長路徑換行（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/D-374.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

**Done：**（lead 2027-01-01）PR #1177 review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1177-review.md`。以下為先前紀錄。

### swe-20262796（2027-01-01）：送審

- `90399c0cc`：`context_command.rs` 新增 `list_item()`，建議項目與逐項明細共用；`usage.md`、筆記。check 與 module_lint 通過。
- 測試 4 項（`d374_`）。**修正前、修正後的實跑結果尚未出來**（背景執行中）。

### Lead 審查 90399c0cc（2027-01-01）：通過，放行

放得下時逐字相同、數字不拆開、中文寬度都有測試。先停掉這個 worktree 裡你自己的測試，再以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d374`，接著做 D-351（含 D-442）。
