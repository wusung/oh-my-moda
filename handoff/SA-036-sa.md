*** Begin File ***
**Task ID:** SA-036
**From:** lead (wD:pT)
**To:** SA
**Assignee:** sa (wD:p18)
**Background:** SA-036 需求為「Background mode」：定義 CLI 在背景模式執行，能在不開啟視窗的情況下執行準備工作。
**Scope:**
- 在 `crates/oh-my-moda-cli/src/main.rs` 新增 `--background` 參數，設定模式為 "background"。
- 使用 `tokio::signal::ctrl_c` 或 `daemonize` crate 實作背景 daemon，並支援 UNIX socket 或 named pipe 接收呼叫。
- 執行條件僅在 background mode 下生效，狀態警告寫入 `logs/ommd.log`。
- 新增 `README.md` 說明 background mode 使用方式，並於 `docs/requirements/sa/REQ-036-background.md` 撰寫詳細說明。
**Acceptance Criteria:**
- `cargo build --workspace` 完成無錯誤，`cargo test --workspace` 通過。
- `ommd --background`（或 `ommd -b`）在背景模式下執行，於 `logs/ommd.log` 中有訊息。
- REQ 文件 `docs/requirements/sa/REQ-036-background.md` 完整且已 commit 至 main，`git log -1 --format=%h` 可取得新 hash。
**Artifact Location:** handoff/SA-036-sa.md
*** End File ***