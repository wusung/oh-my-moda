*** Begin File ***
**Task ID:** SA-037
**From:** swe-28 (wD:p2K)
**To:** test
**Assignee:** test-1 (wD:p2Q)
**Background:** SA-037 的功能已於 worktree `SA-037-swe-28` 中完成實作，需驗證下載及 SHA256 檢查等功能。
**Scope:**
- 於 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-037-swe-28` 執行以下測試指令：
  - `ommd startup-download`（下載檔案至 `$HOME/.ommd/startup/`）
  - 檢查下載檔案 SHA256 是否符合預期
  - `cargo test --workspace` 確保所有單元測試通過
  - `ommd --help` 確認 `--startup-download` 旗標說明正確
- 記錄測試結果於 `docs/test-reports/SA-037-test-report.md`。
**Acceptance Criteria:**
- 下載成功且 SHA256 符合。
- `cargo test --workspace` 回傳 exit code 0。
- 測試報告已提交至 `main`，`git log -1 --format=%h` 可取得新 commit hash。
**Artifact Location:** handoff/SA-037-swe-28-test.md
*** End File ***