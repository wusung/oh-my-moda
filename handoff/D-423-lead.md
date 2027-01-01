**Task ID:** D-423（High，資料遺失）、D-424（Low）

# 貼上超過 64 KiB 被無聲截斷；快取遺失時通知印兩行

**執行者：swe-20262796**，排在 D-413 之後、D-420 之前。worktree（以下簡稱 `<wt>`）：`/home/ubuntu/Workspace/oh-my-moda-wt/D-423-swe-20262796`。

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-201 驗收缺陷」一節（根因、改法、測試）。
- 實測紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-201.md`。

一張 PR、兩個 commit：先 D-423，再 D-424。

## 裁決

1. 64 KiB 上限只套使用者鍵入的原始行，展開後的全文不經上限。
2. 鍵入行真的超過上限時，截斷的警告必須看得到：改用 `terminal_output::print`，並有互動測試驗證警告出現在畫面上。
3. 回合進行中的貼上走 `input_queue.rs`，總量上限也是 64 KiB，同樣不得無聲丟資料。超過時交回輸入列並提示；若現況會遺失，一併修。
4. `queued.rs` 另一個呼叫 `resolve` 的地方也要有測試。
5. D-425（貼上內容加標記）不在本單。

## 必過測試

規格列出的全部，修正前要失敗的先取得失敗結果。1 MiB 案例要比對模型收到的全文長度與結尾，不只檢查開頭。

## 步驟與限制

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-423:`、`D-424:` 開頭，只加明確檔案。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli <篩選字>`，項數要大於 0。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-423.md`。不改 `docs/changelog.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

**Done：**（lead 2027-01-01）PR #1180 review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1180-review.md`。

### Lead 審查 `3e6390614`、`ed019b321`（2027-01-01）：通過

放行腳本：`bash /tmp/lead-pr3/restart.sh d423`（以 Bash 背景執行）。修正前的失敗結果請補記在 Reply。

### swe-20262796（2027-01-01）：D-423／D-424 修正前結果

- Commit：`3e6390614`（D-423）、`ed019b321`（D-424），lead 已審過。
- 修正前實跑（測試套在 `bb672f8d9`）：`d42` 過濾 2 passed、7 failed（run 53019196373）。
- 回合中超過佇列上限的訊息原本就退回輸入列。
- 修正後由 `restart.sh d423` 執行，結果未出。

### Lead（2027-01-01）：放行測試 1 項失敗，測試前提錯誤，不是產品問題

`d423_bang_command_with_large_paste_is_not_truncated`（run 53020096747，其他 8 項通過）：main 上輸入 `!…` 只會送給模型，執行功能是 SA-350，尚未實作，所以等不到 `big_ran`。

改法：改為斷言 stub 收到的文字以 `!: '` 開頭、含完整 70,000 個 `b`、以 `'; touch big_ran` 結尾。對照維持同檔既有的一般貼上案例。測試改名為 `d423_bang_text_with_large_paste_is_not_truncated`，註解同步更新。只改測試，不必再審：check、module_lint 通過後 commit，執行 `bash /tmp/lead-pr3/restart.sh d423`，再把這個 commit 併入 `D-425-swe-20262796`。

### swe-20262796（2027-01-01）：`!` 測試已改

`b014cbe4c`（改名 `d423_bang_text_with_large_paste_is_not_truncated`），check 與 module_lint 通過；`restart.sh d423` 已啟動，結果未出。已併入 `D-425-swe-20262796`（`572a91eb3`）。
