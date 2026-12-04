*** Begin File ***
**Task ID:** SA-036
**From:** lead (wD:pT)
**To:** SA
**Assignee:** sa (wD:p18)
**Background:** 完成背景模式 (background mode) 的 REQ-036 文件編寫與測試。
**Scope:**
- 撰寫 `docs/requirements/sa/REQ-036-background.md`，說明 `ommd --background` 功能、參數、實作方式、測試條件、驗收標準。
- 更新 `crates/oh-my-moda-cli/src/main.rs` 加入 `--background` 旗標與 daemon 化實作（若尚未完成）。
- 編寫對應單元測試與 CI 設定，確保 `cargo test --workspace` 及 `ommd --background` 通過。
**Acceptance Criteria:**
- REQ 文件完成且符合格式（標題、功能描述、FR、NFR、驗收條件、測試條件）。
- 相關程式碼修改已 commit 至 `main`，`git log -1 --format=%h` 可取得新 hash。
- `cargo test --workspace` 及 `ommd --background` 均返回 exit 0。
**Artifact Location:** handoff/SA-036-assignment.md
*** End File ***