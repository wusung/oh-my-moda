**Task ID:** SA-083
**PR:** #255 https://github.com/wusung/oh-my-moda/pull/255
**分支：** SA-083-swe-20261564
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564
**Head：** 7e76fbc4b179cef2dd9608339172f046510c9584
**標題：** 修正 plugin validate/init/uninstall 達標 REQ-063 驗收條件
**開立：** task_pr.py 2026-12-17 07:57:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-083
分支：SA-083-swe-20261564
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564
派工單：/home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564/handoff/SA-083-verify-fail.md（CI FAIL run 49767275759、review agent FAIL PR #209/#249、QA ACCEPTANCE FAIL AC-063-02/03/04/05，驅動本次修正）
原試跑交接單：/home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564/handoff/SA-083-swe-ommd.md

git log --oneline main..HEAD：
7e76fbc4 SA-083: 修正 plugin validate/init/uninstall 使其達標 REQ-063 驗收條件

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/args.rs：validate 欄位從 `plugin`（<PLUGIN>）改為 `path`（<PATH>）；init/new 的 `name` 從 `--name` 必選旗標改為位置參數，`directory` 改為 `--directory` 選項（預設 ~/.claude/skills/），符合 REQ-063 `validate <path>` 與 `init <name>`。
- crates/oh-my-moda-cli/src/commands/plugin/mod.rs：同步分派呼叫（validate 傳 path、init 傳 name、new 委派 init）。
- crates/oh-my-moda-cli/src/commands/plugin/validate.rs：支援 marketplace.json/plugin.json 檔案驗證；語法錯誤回報 line/column 並以非零退出碼結束（AC-063-03）；目錄維持既有 validate_plugin_dir。
- crates/oh-my-moda-cli/src/commands/plugin/init.rs：`ommd plugin init <name>` 預設於 ~/.claude/skills/<name>/ 建立，並產出合法 plugin.json manifest 與 SKILL.md（AC-063-04）。
- crates/oh-my-moda-cli/src/commands/plugin/new.rs：委派 init 邏輯，保持別名一致。
- crates/oh-my-moda-cli/src/commands/plugin/uninstall.rs：移除註冊的同時清除 ~/.claude/skills/<name> 技能目錄，使外掛不再被載入（AC-063-05 / FR-063-05）。
- tests/acceptance/SA-083.sh：同步成無 marketplace 沙盒可驗證的流程（install/disable/enable 同名狀態機；init→install 本地路徑→uninstall 驗證目錄移除）。

驗收條件（REQ-063，隔離沙盒以 target/debug/ommd 實測，7/7 PASS）：
- AC-063-01：`ommd plugin list` 退碼 0，空清單正常輸出「No plugins installed」。✅
- AC-063-02：install 後 list 顯示 enabled；disable 後變 disabled；enable 後復原 enabled（同名狀態機）。✅
- AC-063-03：含語法錯誤的 marketplace.json 執行 `validate <path>`，輸出語法錯誤位置並以非零退出碼結束。✅
- AC-063-04：`ommd plugin init my-test-plugin` 後 ~/.claude/skills/my-test-plugin/ 存在且含合法 plugin.json。✅
- AC-063-05：`ommd plugin uninstall <name>` 後 list 不再列出，且技能目錄已移除。✅

驗證：cargo check --workspace --tests（exit 0）；cargo test --workspace --no-fail-fast（僅既有 PTY 環境測試 d018_input_echo 失敗，與本改動無關）；python3 -I scripts/py/module_lint.py → MODULE-LINT OK 204；tests/acceptance/SA-083.sh 7/7 PASS（exit 0）。
