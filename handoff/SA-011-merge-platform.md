**Task ID:** SA-011
**Branch:** SA-011-swe-1090
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-swe-1090
**Original Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-swe-1090.md
**cargo check last 5 lines:**
warning: virtual workspace defaulting to `resolver = "1"` despite one or more workspace members being on edition 2024 which implies `resolver = "3"`
  |
  = note: to keep the current resolver, specify `workspace.resolver = "1"` in the workspace root's manifest
  = note: to use the edition 2024 resolver, specify `workspace.resolver = "3"` in the workspace root's manifest
  = note: for more details see https://doc.rust-lang.org/cargo/reference/resolver.html#resolver-versions
warning: unused import: `std::collections::HashMap`
 --> crates/oh-my-moda-agent/src/tool/sendmessage.rs:4:5
  |
4 | use std::collections::HashMap;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default
**git log develop..HEAD:**
c3c0d75 Merge branch 'SEMVER-coordinator' into batch-20261206-1248
cc76be4 Merge branch 'SA-010-swe-1081' into batch-20261206-1248
77cc898 platform: Add test and QA reports for D-023
a10562f platform: Move SA-200 test and QA reports to batch worktree
202670b Merge branch 'develop' into batch-20261206-1106
**Changes Made:**
1. Modified `candidate_settings_paths()` in `crates/oh-my-moda-config/src/settings.rs` to respect the `OMMD_SETTING_SOURCES` environment variable for filtering setting sources (user, project, local).
2. Updated `main.rs` to accept `--settings` and `--setting-sources` command line arguments and set the corresponding environment variables (`OMMD_SETTINGS_FILE` and `OMMD_SETTING_SOURCES`) before loading settings.
**Acceptance Criteria:**
- FR-011-01: 系統必須接受 `--settings <file-or-json>` 選項來載入設定檔或 JSON 字串
- FR-011-02: 系統必須接受 `--setting-sources <sources>` 選項來指定要載入的設定來源（用戶、專案、本地）
- FR-011-03: 當同時指定 --settings 和 --setting-sources 時，系統必須適當合並設定，其中 --settings 有最高優先級
- AC-011-01: 執行 `claude --settings ./custom-settings.json --print "test"` 時，系統應該載入指定的設定檔
- AC-011-02: 執行 `claude --setting-sources user,project --print "test"` 時，系統應該只載入用戶和專案設定來源
- AC-011-03: 執行 `claude --settings '{"theme":"dark"}' --print "test"` 時，系統應該載入提供的 JSON 字串設定
- AC-011-04: 執行 `claude --settings ./settings.json --setting-sources user --print "test"` 時，系統應該合併設定檔和用戶設定，其中設定檔優先
- AC-011-05: 執行 `claude --strict-mcp-config --settings ./settings.json --print "test"` 時，系統應該套用 --settings 設定但忽略使用者、專案和本地設定檔