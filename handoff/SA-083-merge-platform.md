**Task ID:** SA-083
**PR:** #255 https://github.com/wusung/oh-my-moda/pull/255
**分支：** SA-083-swe-20261564
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564
**Head：** 142de772b56052806dc8e8fb0f14c3aa467582ab
**標題：** 修正 plugin validate/init/uninstall 達標 REQ-063 驗收條件
**開立：** task_pr.py 2026-12-17 08:50:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-083
分支：SA-083-swe-20261564
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-swe-20261568.md（CI FAIL run 49767275759、review agent FAIL PR #209/#249、PR #255 與 main 衝突；驅動本次修正）
原試跑交接單：/home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564/handoff/SA-083-swe-ommd.md

git log --oneline main..HEAD：
142de772 SA-083: 解決與 main 的合併衝突並重新驗證（修正 PR #255 退回）
7e76fbc4 SA-083: 修正 plugin validate/init/uninstall 使其達標 REQ-063 驗收條件

改了哪些檔與原因：
- tests/acceptance/SA-083.sh：解決與 main 的合併衝突，保留 `init <name>` 位置參數用法（REQ-063）。
- docs/notes/swe/SA-083.md：補 2026-12-17 swe-20261568 筆記（退回項目、根因、教訓）。
- 以 `git merge main`（不 rebase）將 main 併入本分支，解決 PR #255 與 main 的衝突。

代碼層面（已納入本 tree，無新行為改動）：
- install.rs：註冊去重與 entry.name 均以 display_name，與 state::find_plugin 查詢鍵一致（PR #209、PR #249 退回修正）。
- uninstall.rs/enable.rs/disable.rs：共用 state::find_plugin，使用者以本地路徑（./foo-plugin）指稱時亦能命中註冊。

驗收條件（REQ-063，隔離沙盒以 target/debug/ommd 實測）：
- AC-063-01：`ommd plugin list` 退碼 0，空清單正常輸出「No plugins installed」。✅
- AC-063-02：install 後 list 顯示 enabled；disable 後變 disabled；enable 後復原 enabled（同名狀態機）。✅
- AC-063-03：含語法錯誤的 marketplace.json 執行 `validate <path>`，輸出語法錯誤位置並以非零退出碼結束。✅
- AC-063-04：`ommd plugin init my-test-plugin` 後 ~/.claude/skills/my-test-plugin/ 存在且含合法 plugin.json。✅
- AC-063-05：`ommd plugin uninstall <name>` 後 list 不再列出，且技能目錄已移除。✅

本機驗證：cargo check --workspace --tests（通過）；python3 -I scripts/py/module_lint.py（MODULE-LINT OK 204）；cargo test --workspace --no-fail-fast（僅 3 個與本改動無關的既存失敗：import tempdir 路徑比較、d018 PTY、sa201 貼上 PTY；來源檔與 main 相同）。
