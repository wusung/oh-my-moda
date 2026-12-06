**Task ID:** SA-011
**Branch:** SA-011-swe-1090
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-swe-1090
**Original Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-swe-1090.md
**cargo check last 5 lines:**
  |
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.28s
**git log develop..HEAD:**
f2b3481 SA-011: Resolve merge conflict in main.rs by combining --settings/--setting-sources with restored session and tool allowlist/denylist arguments
fabed19 SA-011: Fix --settings and --setting-sources command line arguments implementation
1161a56 SA-011: Resolve merge conflict by combining --settings/--setting-sources with restored session and tool allowlist/denylist arguments
d44f7ac SA-011: Implement --settings and --setting-sources command line arguments
**Changes Made:**
1. Resolved merge conflict in oh-my-moda/main.rs by combining changes from both branches:
   - Preserved the new `--settings` and `--setting-sources` arguments from our branch.
   - Restored the previously removed arguments (`--resume`, `--continue`, `--allowed-tools`, `--disallowed-tools`, `teleport`) from the batch branch.
   - Added logic to set environment variables `OMMD_SETTINGS_FILE` and `OMMD_SETTING_SOURCES` from the new arguments.
   - Applied tool allowlist/denylist from settings and command line arguments in the Session command.
2. No other files were modified.
**Acceptance Criteria:**
- FR-011-01: 系統必須接受 `--settings <file-or-json>` 選項來載入設定檔或 JSON 字串
- FR-011-02: 系統必須接受 `--setting-sources <sources>` 選項來指定要載入的設定來源（用戶、專案、本地）
- FR-011-03: 當同時指定 --settings 和 --setting-sources 時，系統必須適當合併設定，其中 --settings 有最高優先級
- AC-011-01: 執行 `claude --settings ./custom-settings.json --print "test"` 時，系統應該載入指定的設定檔
- AC-011-02: 執行 `claude --setting-sources user,project --print "test"` 時，系統應該只載入用戶和專案設定來源
- AC-011-03: 執行 `claude --settings '{"theme":"dark"}' --print "test"` 時，系統應該載入提供的 JSON 字串設定
- AC-011-04: 執行 `claude --settings ./settings.json --setting-sources user --print "test"` 時，系統應該合併設定檔和用戶設定，其中設定檔優先
- AC-011-05: 執行 `claude --strict-mcp-config --settings ./settings.json --print "test"` 時，系統應該套用 --settings 設定但忽略使用者、專案和本地設定檔