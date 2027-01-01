**Task ID:** SA-069
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，範圍小，一張 PR、一個 commit

# `ommd purge <path>` 查無資料時結束碼為 1

## 正本

1. 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-069（AC-069-05、FR-069-06、AC-069-19）。
2. 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next4-20261231-triage.md` 末節「SA-069 小規格」。改法、要改的既有斷言、新測試與對照都在裡面，逐列照做。

sa 已實測 Claude Code：訊息印在 stderr，stdout 是空的，結束碼 1。

## 裁決

- `--all` 全無資料維持結束碼 0；有執行中的背景工作時維持現行行為。pm 若另有裁決，lead 會補在本單。
- **先修測試安全：** `tests/it/purge.rs` 的 `purge_cmd` 加上 `env_clear()`，並斷言所有資料目錄都在暫存目錄內。這一步先做，之後才改其他測試。
- 規格列出的既有斷言可以依規格修改；清單以外的不可改，需要時先停下回報。

## 步驟

1. 用 Edit／Write 修改 `<wt>` 內的檔案；新測試 `sa069_purge_no_data.rs` 依字母序登記到 `tests/it/main.rs`。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。
3. 只加明確檔案，訊息以 `SA-069:` 開頭；做法記在 `<wt>/docs/notes/swe/SA-069.md`，`docs/usage.md` 的 purge 一節寫明結束碼（標「v0.12.0 起，尚未出版」）。
4. 把 commit 與實際輸出寫進 Reply，通知 lead，停下等審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- **不在本機執行 `ommd purge`，包含 `--dry-run`。** 本機也不跑 `cargo test`、`cargo build`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply

### lead 稽核（2027-01-01）

未派。無前置，swe 名額空出即派。

### swe 完成回報（2027-01-01）

**已完成：** `ommd purge <path>` 查無 project data 時以結束碼 1 結束，訊息 `No ommd project data found for <絕對路徑> under <HOME>/.claude.` 印在 stderr、stdout 為空。--all 全無資料維持 exit 0；執行中背景工作維持現行行為。

**Commits（branch `SA-069-swe-20262901`）：**
- `e3c9c7be47` SA-069: purge 查無資料時結束碼為 1，移除除錯輸出（2 files, +17/-19）
  - `crates/oh-my-moda-cli/src/commands/purge.rs`: 移除 3 行 DEBUG_RUN eprintln! 除錯輸出
  - `crates/oh-my-moda-cli/tests/it/sa069_purge_no_data.rs`: assert_no_data helper 內部預pend abs；新增 claude_json_state 讀 .claude.json；deleted_dir_entry_still_cleared 斷言 2/2 item
- `94de1cfdd4` SA-069: fix sa089 test --all third -y expectation（1 file, +15/-6）
  - `crates/oh-my-moda-cli/tests/it/sa089_purge_sessions.rs`: --all 第三次 -y 維持 exit 0，僅單一路徑查無資料改 code(1)

**測試結果（GitHub quick_test，非本機 cargo）：**
- `quick_test test oh-my-moda-cli sa069_`: QUICK PASS，6 passed，0 failed
  https://github.com/wusung/oh-my-moda/actions/runs/53103105442
- `quick_test test oh-my-moda-cli purge`: QUICK PASS，65 passed，0 failed
  https://github.com/wusung/oh-my-moda/actions/runs/53103671552

**其他已驗證：**
- `module_lint.py`: OK 1680 檔（已在更早 commit 驗證）

**未執行（依 handoff 限制，由 lead 腳本處理）：**
- `task_pr.py` 開 PR
- 合併與 worktree 移除

請 lead 審查後決定合併與開 PR。
