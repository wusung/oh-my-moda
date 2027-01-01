**Task ID:** D-418
**PR:** #1153 https://github.com/wusung/oh-my-moda/pull/1153
**分支：** D-418-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-418-swe-20262792
**Head：** 329f11b5138a8d8b7990c63fdf099229a4464a94
**標題：** 外掛的 install 命令不再執行，只列出提示（下修 callsites.json spawn 規則）
**開立：** task_pr.py 2027-01-01 12:41:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-418
**分支:** D-418-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-418-swe-20262792
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-418-swe-20262894.md
**退回檔:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-418-verify-fail.md（CI FAIL run 53084415183 job=lint；與 main 衝突）

**大量刪除：** 移除執行外掛 install 命令的程式，以及只測這個執行點的既有測試

外掛的 SKILL.md 只要寫 `install: <命令>`，`ommd plugin install` 與 `plugin update` 就會以使用者權限執行它，不顯示也不詢問，managed 設定也擋不住。Claude Code 沒有這個欄位。

- 不再執行這個命令，只在 stderr 列出，由使用者自行決定。命令中的控制字元會跳脫顯示。
- 本機目錄、zip、網址、git 安裝與 `plugin update` 都相同；安裝照常完成，結束碼不變。
- `--json` 的 `commandPrinted`、`commandFailed` 保留，固定為 `false`。

安裝紀錄在取得外掛期間損壞時還原舊版的測試仍保留，改由測試用的下載伺服器觸發。

Commit 329f11b51（本次修正）：
- scripts/callsites.json：spawn 規則 cli/commands/plugin/install.rs 由 1 次下修為 0 次（D-418 已移除 plugin install 命令的 spawn 呼叫，callsite_lint 以 1 -> 0 FAIL）。
- docs/notes/swe/D-418.md：補 2027-01-01 swe-20262894 筆記（結果／根因／教訓）。

先前提交 dda39b3bf（D-418 核心實作）：外掛宣告的 install 命令不再執行，改在 stderr 列出跳脫後的命令文字，安裝/update 照常完成且結束碼不變；--json 的 commandPrinted/commandFailed 保留並固定為 false；刪除 install.rs 的 run_each_install_command/run_install_command/warn_failed_commands/Fetched::install/INSTALL_COMMAND_TIMEOUT_SECS 與 install/tests.rs，新增 report_install_commands，archive.rs/git_install.rs/update/git.rs 呼叫點同步改為 Fetched::new/report_install_commands；測試方面刪除僅測執行點的既有測試，d329/d276 的安裝紀錄損壞測試改由下載期間存檔模擬（stub.write_on_get），新增 d418_plugin_install_command.rs 並註冊於 tests/it/main.rs，涵蓋目錄/zip/git 安裝、update、--json 單一物件與兩欄固定 false、無 install 欄位不提示、控制字元跳脫與標記檔不建立。

Commit b8659c5059：Merge branch 'main' 解決與 main 衝突。

`git log --oneline main..HEAD`：
329f11b513 D-418: 下修 callsites.json spawn 規則（install.rs 已移除 spawn 呼叫）；補 2027-01-01 swe-20262894 筆記
b8659c5059 Merge branch 'main' into D-418-swe-20262792
dda39b3bf7 Merge branch 'main' into D-418-swe-20262792
3ff30fa9d4 Merge branch 'main' into D-418-swe-20262792
99747f07ad D-418: 併入 main 解決 PR #1153 與 main 衝突；補 2027-01-01 swe-20262871 修正輪筆記
18967599f0 D-418: 補 2027-01-01 swe-20262837 修正輪筆記（merge-guard 大量刪除理由）
310d0786b7 D-418: 併入最新 main 解決 PR #1153 與 main 衝突；補 2027-01-01 修正輪筆記
90cd8114b9 Merge branch 'main' into D-418-swe-20262792
868f4c809d Merge branch 'main' into D-418-swe-20262792
95f839ce92 Merge branch 'TESTLIST-anchors' into D-418-swe-20262792
97712c65dc Merge branch 'main' into D-418-swe-20262792
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
07cc12b0f6 Merge branch 'main' into D-418-swe-20262792
67c97460b8 D-418: 控制字元案例的 frontmatter 改為合法 YAML
446470ea74 D-418: 外掛宣告的 install 命令不再執行
8ef93bfdbd D-418: 外掛 install 命令被執行的重現測試

驗收條件（D-418-merge-platform.md）：
- 外掛的 install 命令不再執行，只在 stderr 列出；管理設定擋不住（D-418 core）
- --json 的 commandPrinted/commandFailed 保留固定 false
- 安裝照常完成，結束碼不變（本機/zip/網址/git/update 皆同）
- crates/ 淨刪超過 150 行，PR 說明首行已寫「大量刪除」理由，符合 merge-guard 要求
- 本地 cargo check oh-my-moda-cli QUICK PASS local 329f11b51；d418_ 測試 QUICK PASS（GitHub run 53089615554，5 項通過）

本輪只開 task PR，不合併、不移除 worktree、不直接執行 gh。
