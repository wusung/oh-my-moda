**Task ID:** D-412
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium；可派，一個 commit
**前置：** D-414。

# managed 設定的 `autoCompactWindow` 等鍵不生效

規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「managed 的 `autoCompactWindow` 等鍵不生效」一節（原因、改法、測試）。

## 裁決

1. 新增只給讀取端使用的 `read_candidates()`，**不可把 managed 加進 `settings_candidates()`**，否則 `/recap` 等命令會寫進 managed 檔。
2. 五個鍵一起修：`autoCompactWindow`、`autoCompactEnabled`、`alwaysThinkingEnabled`、`showTurnDuration`、`sessionRecap`。先寫測試；修正前就通過的鍵代表沒有缺陷，從產品改動中移除並回報。
3. `--autocompact` 與 `CLAUDE_CODE_AUTOCOMPACT_WINDOW` 的現行順序不變。
4. `/autocompact`、`/recap` 在 managed 有值時，畫面要說明由 managed 設定決定；不可顯示已變更。
5. `context.autoCompactWindow` 寫成數字的問題不在本單。

## 步驟與限制

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。先寫測試並確認修正前失敗，再改。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-412:` 開頭，只加明確檔案。
- managed 檔一律用 `OMMD_MANAGED_SETTINGS_FILE` 指到暫存目錄，不寫入真實的 `/etc`；隔離 HOME。
- 本機不跑 `cargo test`、`cargo build`；測試用 `quick_test.py test oh-my-moda-cli d412_`，項數要大於 0。不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-412.md`。
- hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 補充（2027-01-01，依 triage 複核）

1. **等 D-414 合入後才派。** D-414 把 managed 的讀取改成啟動時的快照。本單的 `read_candidates()` 不可再直接讀 managed 檔，要使用快照，否則檔案執行中被改動時兩邊結果不同。
2. 補一個漏掉的讀取端：`cli/src/commands/autocompact.rs` 的 `effective_window`（第 137～160 行附近）只讀單一可寫設定檔。順序改為：環境變數 → managed → 該設定檔。`run` 寫入的目標不變。
3. 測試加一項：managed 設了 `autoCompactWindow`，`/autocompact` 顯示的值與實際採用的值相同；對照移除 managed 後顯示使用者的值。
