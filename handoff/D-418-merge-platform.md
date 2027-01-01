**Task ID:** D-418
**PR:** #1153 https://github.com/wusung/oh-my-moda/pull/1153
**分支：** D-418-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-418-swe-20262792
**Head：** 3ff30fa9d434963b0882e4030fb82107301db81b
**標題：** 修正輪：合併 main 解決 PR #1153 與 main 衝突；lint 與 d418_ 測試通過
**開立：** task_pr.py 2027-01-01 11:00:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-418
**分支：** D-418-swe-20262792
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-418-swe-20262792
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-418-swe-20262826.md
**退回檔：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-418-verify-fail.md（PR #1153 與 main 衝突 head 18967599f0；CI lint job=lint 於 prior head 已通過；merge-guard FAIL 於 18967599f0 已補大量刪除理由）

本次修正（只修本任務退回項目：與 main 衝突）：
1. `git merge main`（不 rebase／force），將最新主線併進分支；自動合併無衝突，建立 merge commit；`oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 手動解衝突，保留本任務的 `mod d418_plugin_install_command;`，並合入 main 的 `mod d420_session_start_long;`、`mod sa415_param_rules;`，維持字母序；`docs/usage.md` 自動合併。
2. 補交 2027-01-01 swe-20262871 修正輪筆記（docs/notes/swe/D-418.md：結果、根因、教訓），與修正同一個 commit。

驗證（本輪）：
- `module_lint.py --repo <worktree> --base main` → MODULE-LINT OK 1677
- `quick_test.py test oh-my-moda-cli d418_` → QUICK PASS run 53078947043（5 項通過）

`git log --oneline main..HEAD`：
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

行為不變：不再執行外掛宣告的 install 命令，只在 stderr 列出（控制字元跳脫顯示）；安裝照常完成、結束碼不變；`--json` 的 `commandPrinted`、`commandFailed` 保留固定 `false`；損壞時還原舊版的測試仍保留；未改外掛 install 行為以外的程式邏輯；未動「屬其他任務」條件。

驗收條件：
- 與 main 無衝突（`git merge main` 已合併，PR 可合併）
- `module_lint.py --base main` → MODULE-LINT OK
- `quick_test.py test oh-my-moda-cli d418_` → QUICK PASS（本輪 run 53078947043，5 項通過）
- 未改外掛 install 行為以外的程式邏輯；未動「屬其他任務」條件

**大量刪除：** crates/ 淨刪除 442 行（新增 290）：oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs(-106)、oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install/tests.rs(-143)、oh-my-moda/crates/oh-my-moda-cli/tests/it/d329_damaged_registry.rs(-48)。原因：D-418「外掛的 install 命令不再執行」——外掛 SKILL.md 的 `install` 欄位不再以使用者權限執行，`report_install_commands` 只在 stderr 列出並跳脫控制字元，`--json` 的 `commandPrinted`、`commandFailed` 固定 `false`；舊的 install-執行測試（tests.rs、d329_damaged_registry.rs）由新測試 d418_plugin_install_command.rs 取代（驗證不執行外掛 install 命令、安裝照常完成、結束碼不變）。所有刪減皆出自 D-418 自身 commit（446470ea74、8ef93bfdbd、67c97460b8），`git merge main`（07cc12b0f6、90cd8114b9、3ff30fa9d4…）僅自動合入主幹且未解衝突蓋掉主幹既有程式碼（main.rs 衝突僅保留本任務與 main 兩側的 mod 宣告，未刪除 main 既有程式碼）。
