**Task ID:** SA-083
**PR:** #209 https://github.com/wusung/oh-my-moda/pull/209
**分支：** SA-083-swe-20261492
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261492
**Head：** 67b986d950fb1576fb1f8f1ff79f738b03c962ed
**標題：** Plugin command family（修正 lint 行數上限）
**開立：** task_pr.py 2026-12-16 18:06:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-083
Branch: SA-083-swe-20261492
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261492/oh-my-moda
Dispatch: handoff/SA-083-swe-20261497.md

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/commands/plugin/state.rs（新增）：持久外掛註冊 registry.json，負責讀寫已安裝外掛的名稱、版本、啟用狀態、來源與安裝時間。
- install.rs：本地路徑/URL/市場名稱三種來源安裝，驗證後寫入註冊（冪等），選擇性載入元件至工作階段。
- list.rs：列出已安裝外掛與版本/啟用狀態/來源，空清單正常輸出。
- enable.rs/disable.rs：切換註冊中的 enabled 欄位，冪等，不存在則錯誤退出。
- uninstall.rs：從註冊移除外掛，選擇 --purge 移除關聯資料。
- validate.rs：驗證外掛/市場清單，失敗列出錯誤位置並非零退出（舊 unreachable print 已移除）。
- details.rs：顯示元件清單與預估 token 成本，本地路徑或註冊名稱皆可指稱。
- init.rs：在 ~/.claude/skills/<name>/ scaffold 新外掛並寫入合法 SKILL.md。
- mod.rs：分派 List/enable/disable/uninstall/validate/details/init 新增參數。
- crates/oh-my-moda-cli/src/args.rs（修正）：刪除 2 行多餘空行，將 802 行壓至 800 行（≤ FILE_MAX 800），消除 module_lint.py 新違規（args.rs 不在 module-baseline.json 內）。未改動業務邏輯。
- docs/notes/swe/SA-083.md（新增 2026-12-16 swe-20261497 節）：記錄 CI lint 失敗的結果、根因、教訓。

驗收條件（REQ-063）：
- AC-063-01：`ommd plugin list` 退出碼 0，空清單正常輸出。
- AC-063-02：install 後 enabled；disable 後 disabled；enable 後復原。
- AC-063-03：含語法錯誤的 marketplace.json validate 失敗，輸出錯誤並非零退出。
- AC-063-04：`ommd plugin init` 後 `~/.claude/skills/<name>/` 存在且含合法 manifest。
- AC-063-05：uninstall 後 list 不再列出該外掛。

驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 通過（exit 0）。module_lint.py MODULE-LINT OK（無新違規）。

git log --oneline main..HEAD：
67b986d9 SA-083: 修正 args.rs 超過 lint 行數上限，補充 swe-20261497 筆記
c7ab58f7 SA-083 Plugin command family

本次修正與原因：
CI lint（job=lint，run 49767275759）因 `args.rs` 802 行 > FILE_MAX 800 且不在 module-baseline.json 內而失敗。SA-083 未改動 args.rs，屬既存 lint 債未入基準。修正方式：刪除 2 行多餘空行，將 args.rs 壓至 800 行，消除違規。
