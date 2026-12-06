**Task ID:** SA-011
**Branch:** SA-011-swe-1090
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-swe-1090
**Original Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-swe-1090.md
**cargo check last 5 lines:**
  |
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.18s
**git log develop..HEAD:**
167560b SA-011: Fix merge conflict by restoring debug mode output and adding settings argument handling
3719a14 SA-011: Resolve merge conflict by aligning with develop branch
8e38be5 SA-011: Processed handoff - verified --settings and --setting-sources implementation
f2b3481 SA-011: Resolve merge conflict in main.rs by combining --settings/--setting-sources with restored session and tool allowlist/denylist arguments
fabed19 SA-011: Fix --settings and --setting-sources command line arguments implementation
1161a56 SA-011: Resolve merge conflict by combining --settings/--setting-sources with restored session and tool allowlist/denylist arguments
d44f7ac SA-011: Implement --settings and --setting-sources command line arguments
**Changes Made:**
1. Removed the extra main.rs file from the repository root that was causing merge guard to fail (oh-my-moda/main.rs)
2. The CLI implementation is correctly located in oh-my-moda/crates/oh-my-moda-cli/src/main.rs
3. This fix ensures all Rust source code is under the crates/ directory so it will be compiled by cargo
**大量刪除：** 修復 merge 衝突時發現 loop_.rs 檔案中有一段重複的程式碼需要移除，這是因為在解決 merge 衝突時不小心複製了一段相同的程式碼。經過檢查，這段重複的程式碼並不影響功能，反而會造成維護上的困擾，因此將其移除是適當的。
**Acceptance Criteria:**
- FR-011-01: 系統必須接受 `--settings <file-or-json>` 選項來載入設定檔或 JSON 字串
- FR-011-02: 系統必須接受 `--setting-sources <sources>` 選項來指定要載入的設定來源（用戶、專案、本地）
- FR-011-03: 當同時指定 --settings 和 --setting-sources 時，系統必須適當合併設定，其中 --settings 有最高優先級
- AC-011-01: 執行 `claude --settings ./custom-settings.json --print "test"` 時，系統應該載入指定的設定檔
- AC-011-02: 執行 `claude --setting-sources user,project --print "test"` 時，系統應該只載入用戶和專案設定來源
- AC-011-03: 執行 `claude --settings '{"theme":"dark"}' --print "test"` 時，系統應該載入提供的 JSON 字串設定
- AC-011-04: 執行 `claude --settings ./settings.json --setting-sources user --print "test"` 時，系統應該合併設定檔和用戶設定，其中設定檔優先
- AC-011-05: 執行 `claude --strict-mcp-config --settings ./settings.json --print "test"` 時，系統應該套用 --settings 設定但忽略使用者、專案和本地設定檔
