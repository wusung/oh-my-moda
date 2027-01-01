**Task ID:** D-446
**PR:** #1210 https://github.com/wusung/oh-my-moda/pull/1210
**分支：** D-446-swe-20262905
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-446-swe-20262905
**Head：** 4afe9fefd417d3b935d10bf856bce00f30ca6dff
**標題：** --dangerously-skip-permissions 生效
**開立：** task_pr.py 2027-01-01 18:10:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 補上 `d446_skip_permissions.rs` 的 deny 規則測試（重推：解決與 main 衝突）

新增 `d446_flag_keeps_deny_rules`，驗證 `--dangerously-skip-permissions` 不得繞過 `permissions.deny`：

- 帶旗標且設定 `permissions.deny: ["Write"]` → write 命令不得執行（標記檔未建立），程序正常結束（exit 0）。
- 對照組：相同旗標，不設 deny 規則 → 放行並寫入檔案。

既有測試保留（未改產品碼）：
- `d446_flag_allows_write`：僅帶旗標 → 工具放行並寫入。
- `d446_no_flag_denies_write`：不帶旗標 → 預設 Manual 拒絕，不寫入。
- `d446_flag_with_bypass_gate_denied_and_warns`：旗標 + `disableBypassPermissionsMode: "disable"` → 不放行，並印 `permission-mode-gate ... requested=BypassPermissions fallback=Manual`。
- `d446_flag_overrides_permission_mode`：旗標 + `--permission-mode plan` → 以旗標為準，stderr 印說明。

quick_test `oh-my-moda-cli d446_`：5 項 QUICK PASS。

不改產品碼；測試若失敗代表產品有缺陷。

本次修正：與 main 合併解決 PR #1210 衝突（`git merge main`，不 rebase），衝突點在
`oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`（保留 main 補上的 `// d421`～`// d443` 註記與 `mod d428_forged_gitfile;`，將 `mod d446_skip_permissions;` 遷至字母正確位置）。並補寄 `docs/notes/swe/D-446.md` 2027-01-01 swe-20262948 交接筆記節（結果、根因、教訓）。

驗收條件：見 `handoff/D-446-merge-platform.md`（5 項 QUICK PASS；不改產品碼）。
