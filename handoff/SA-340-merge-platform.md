**Task ID:** SA-340
**PR:** #946 https://github.com/wusung/oh-my-moda/pull/946
**分支：** SA-340-swe-20262574
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-340-swe-20262574
**Head：** 6146468c5bd6519fad4efd79987b0450b4d84082
**標題：** SA-340: 沙箱預設隱藏憑證位置，新增 filesystem.allowRead
**開立：** task_pr.py 2026-12-29 06:13:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-340
**分支：** `SA-340-swe-20262574`
**worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-340-swe-20262574`
**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-340-swe-20262574.md`
**規格：** REQ-073 FR-073-18（預設隱藏）、FR-073-09（專案層鎖定）、AC-073-27～30

## 改動摘要

- **設定**（`oh-my-moda-config`）：新增 `sandbox.filesystem.allowRead`、`sandbox.credentials.preset`（`standard`／`none`，無效值視為 `standard` 並警告一次）。可信任來源清單 `trusted`（使用者層、`--settings`、managed；不從設定檔反序列化）。專案層的 `preset` 一律忽略；鎖定時移除專案層的 `allowRead`。
- **文字檢查**：`deny_read_hit_allowing`，allowRead 只在嚴格更深時放行；文字檢查套用專案層限制。
- **憑證位置**（`oh-my-moda-agent/src/tool/sandbox/credentials.rs`、`policy.rs`、`bwrap.rs`）：清單一服務一筆（SSH、AWS、Google Cloud、Azure、Okta、Vault、Terraform、GnuPG、Claude Code、ommd）。解析後的路徑才判斷信任；連結換到另一個憑證位置不採用；會話中換連結仍隱藏；`~/.ssh` 只開放一般檔案的公開檔。
- **啟動提示**（stderr，程序內一次，只列實際存在且被隱藏的服務）與**寫入附註**（沙箱內命令失敗且輸出提到隱藏路徑時）。
- **`ommd sandbox`**：顯示 `filesystem.allowRead` 與 `credentials.preset`；說明文字更新。
- **文件**：根目錄 `docs/usage.md` 新增「憑證位置」小節（標註 v0.12.0 起）；`docs/notes/swe/SA-340.md`。

## 行為變更（changelog 須寫明）

v0.12.0 起，沙箱內預設讀不到上列憑證位置。沙箱內經 SSH 的 `git push`、`aws`、GPG 簽章等命令可能失敗；沙箱內執行的 ommd 讀不到已儲存的登入。重新開放方法：`sandbox.filesystem.allowRead`、`allowWrite`、`--add-dir`；全部關閉用 `sandbox.credentials.preset: "none"`。`excludedCommands`、Read 工具、hooks、MCP 仍讀得到。

## 驗收條件與測試

- **AC-073-27**（預設清單）：`sa340_credentials.rs` `every_listed_location_is_hidden_and_the_rest_is_readable`、`credentials_link_to_elsewhere_is_hidden_at_both_paths_and_hinted`、`write_into_hidden_location_fails_with_note_and_leaves_no_file`、`startup_hint_is_printed_once_on_stderr_with_the_listed_services`、`no_startup_hint_when_home_has_no_listed_location`。
- **AC-073-28**（重新開放）：`allow_read_of_whole_directory_reopens_it`、`allow_read_of_one_file_reopens_only_that_file`、`allow_write_of_directory_is_readable_and_writable`、`allow_read_of_home_does_not_reopen_credentials`、`add_dir_into_credentials_is_readable_and_writable`、`settings_file_with_preset_none_opens_everything_without_hint`、`preset_none_keeps_user_deny_read`、`invalid_preset_keeps_hiding_and_warns_once_without_echoing`。
- **AC-073-29**（專案層）：`project_settings_cannot_reopen_credentials_in_either_file`。
- **AC-073-30**（範圍與 allowRead）：`excluded_command_reads_credentials_without_hint`、`disabled_sandbox_reads_credentials_without_hint`、`locked_project_allow_read_does_not_reopen_credentials`、`project_allow_read_inside_deny_read_dir_is_ignored_when_locked`、`deny_read_on_file_wins_over_allow_read_on_directory`。
- 單元測試：`credentials/tests.rs`、`policy/tests.rs`、`permission/allow_read_tests.rs`、config `settings`。

## 驗證

- 本機：`quick_test.py check`（config、agent、cli，含 `--tests`）通過；`module_lint.py` 最後一行 `MODULE-LINT OK 1162`。本機不跑 `cargo test`。
- GitHub quick runner（head `6146468c5`）：
  - config `--lib sandbox`：PASS（35），run 52394774509（在 `6d4313813` 上跑，之後僅改文件）
  - agent `--lib sandbox`：PASS（71），run 52395034895
  - cli `sa340_`：29 項全部 `SKIPPED（未驗證）`（runner 沒有 `socat`），run 52395279931，**不算驗證**
  - cli `sa093_`：25 項中 19 項 `SKIPPED`，run 52395609295
  - cli `d226_`：28 項中 27 項 `SKIPPED`，run 52395930383
- **注意（lead 更正）**：略過的測試在 libtest 仍顯示 `ok`，上一版說明誤寫成「沒有 `SKIPPED`」。沙箱整合測試（AC-073-27～30）只由本 PR 的完整 CI 驗證：該 job 安裝 `socat`，`bwrap self-check: PASS` 後設定 `OMMD_TEST_REQUIRE_BWRAP=1`，缺工具會直接失敗。合併前須確認 CI log 的 `sa340_` 為實際執行。

## 分支 commit

```
6146468c5 SA-340: 使用說明註明版本（v0.12.0 起）
12de5c2ad SA-340: 使用說明改為根目錄正本（docs/usage.md）
6d4313813 Merge branch 'main' into SA-340-swe-20262574
4d50647e6 SA-340: 使用說明與實作筆記
abe72ce32 SA-340: 整合測試涵蓋驗收條件 27～30（B）
03c1b7c9b SA-340: 裁決 10、11 退回修正（程式）
077000ad4 SA-340: ommd sandbox 狀態輸出（裁決 12）
694369137 SA-340: 啟動提示與寫入附註（裁決 9～11）
439fe76f5 SA-340: module_lint FAIL 修正（permission 測試搬出）與 plan 單元測試
5761c5182 SA-340: 修正 lead 審查 6e6b6f08b 的 3 點
6e6b6f08b SA-340: 修正 lead 審查退回的 5 點（FR-073-18）
8aa9fc126 SA-340: 憑證位置接入 policy（FR-073-18）
84de21afd SA-340: 憑證位置清單與專案層 allowRead 過濾（FR-073-18）
fe422807b SA-340: denyRead 文字檢查認得 allowRead（裁決 8）
ccd772391 SA-340: 修正 lead 審查三點（managed-only 信任、preset 型別、收信任時機）
459ebf702 SA-340: 設定層新增 credentials.preset、filesystem.allowRead 與可信任來源清單
```

統計：22 個檔案，+1646／-45（crates +1575／-43）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #946 c04196f0bf2a96add8d78c74479eeb7e090dd417（pr_merge.py）
