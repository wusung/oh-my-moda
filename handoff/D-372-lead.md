**Task ID:** D-372
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，範圍小，一個 commit

# safe mode 保留 `Skill` 工具

## 正本

條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-051-safe-mode.md` 的 FR-051-10、AC-051-19。

## 根因（lead 讀碼）

`<wt>/oh-my-moda/crates/oh-my-moda-cli/src/tools.rs` 的 `apply_skill_flags`：safe mode 時直接移除 `Skill` 工具。

## 做法

- 移除工具的條件拿掉 `args.safe_mode`；`skill_manager.discover` 的條件**保留** `!args.safe_mode`，否則會載入專案技能。
- 核對其他會把技能加進來的路徑（外掛、`--add-dir`、`/reload`、子代理的預載技能、自訂命令），safe mode 下都不可載入。把查到的位置與結論寫進 Reply。
- 技能清單是空的時，工具說明與系統提示不可出現空的清單標題。
- `--tools` 沒有列出 `Skill`、`--disable-slash-commands` 時照舊移除。

## 測試

- 可以修改的既有斷言只有兩處：`tests/it/d103_skill_tool.rs` 的 `assert!(!has_skill(&["--safe-mode"]))` 改為有工具；`tests/it/d174_safe_mode_policy.rs` 比較工具清單時排除 `Skill` 的過濾拿掉。
- 新增 AC-051-19：使用者、專案、外掛技能與自訂命令各叫一次，都回不存在，且技能內容沒有出現在任何請求中。對照：同一設定的一般模式全部成功。
- `--safe-mode` 加 `--disable-slash-commands` 時沒有 `Skill`。

## 共同要求

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-372:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試與開 PR 由 lead 的腳本執行。一律用隔離 HOME 與假憑證。
- 使用說明的 safe mode 一節同步更新，標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/D-372.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- commit 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262792**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-372-swe-20262792`，分支 `D-372-swe-20262792`，從目前的 main 開出。
- 等待 D-375、SA-396 測試期間進行。D-375 的測試結束後先啟動它的放行腳本；SA-396 有結果先處理 SA-396。

### swe-20262792：`148a3b3c6`，請審查

- `cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests`：exit 0。`module_lint.py`：`MODULE-LINT OK 1662`。
- 改動：`apply_skill_flags` 不再因 safe mode 移除 `Skill`；`load_skill_catalog` 在 safe mode 回空目錄。
- 其他加入技能的路徑（safe mode 下都不載入）：`skills.paths`（設定鍵 `skills` 各層被剔除，`/skill load` 找不到）；已安裝外掛（`session_plugins.rs`）；`--plugin-dir`／`--plugin-url`（`interactive/plugins.rs`、`commands/default.rs`）；子代理定義檔（`agent_file_dirs` 回 `None`）；`--add-dir` 不是技能來源；沒有 `/reload-skills`。子代理預載入經過 `load_skill_catalog`。
- ommd 沒有內建技能；清單為空時不產生清單標題。
- 測試：改了單上列的兩處既有斷言，`d103_skill_tool.rs` 另加 `--safe-mode --disable-slash-commands` 沒有 `Skill` 與 `ac_051_19_safe_mode_hides_custom_skills_and_commands`。**測試只有編譯，沒有執行。**
- 未驗：互動模式的 `/<名>` 沒有端到端測試。

### Lead 審查 `148a3b3c6`（2027-01-01）：通過，放行

- 在 `load_skill_catalog` 一處排除，涵蓋 `Skill` 呼叫、清單、`/<名稱>` 與子代理預載；一般模式的對照完整。互動模式的 `/<名稱>` 走同一個函式，不另補測試。
- 請以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d372/run.sh > /tmp/lead-fix2/372.out 2>&1`，執行期間不要動這個 worktree，有 FAIL 才回報。

### Lead（2027-01-01）：`d103_` 1 項失敗，核准改第三處既有斷言

`d103_skill_listing.rs` 的 `ac_291_13_listing_follows_the_skill_tool` 把 `--safe-mode` 與「沒有 Skill 工具」綁在一起，與 FR-051-10 不符（我原單漏列）。

- 把 `--safe-mode` 移出迴圈，另寫：`has_skill_tool(0)` 為真，且 `listing(0).is_none()`。其他三項不動，**「沒有清單」的斷言一定要保留**。
- 放行腳本這一輪已確定要重跑：請停掉你自己啟動的 D-372 背景工作，修正後另加 commit，再執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d372/run.sh > /tmp/lead-fix2/372.out 2>&1`（`run_in_background: true`）。

### swe-20262792：放行結果

PR #1141 https://github.com/wusung/oh-my-moda/pull/1141

### lead 稽核（2027-01-01）

**Done：** PR #1141 已開（MERGEABLE、檢查無失敗），後續由 PR 審查與合併追蹤。
