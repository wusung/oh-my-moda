**Task ID:** D-187-fix-version-stderr（修正 D-187 合入 main 後的部署回歸：`ommd --version` 多出 stderr 警告，main 部署 FAIL）
**From:** triage（wD:pF8）
**To:** swe
**Assignee:** swe-20262463
**Background:** main 393ce77（PR #834 D-187）合入後，`scripts/deploy-ommd.sh` 的 CI 執行檔 `--version` 預檢失敗（deploy-main.log：`DEPLOY FAIL … 實得「Warning could not register this processs working directory for cleanup tools …」`，CI run 51872412562 本身為 success）。根因（triage 已重現）：`proc_privacy::start()`（main.rs:106 緊接的一行）在 `--version` 也呼叫 `active_registry::enroll()`；沒有 HOME 時（deploy 的 bwrap 隔離環境 `--unshare-all` 無 HOME，或 `env -i` 無 HOME）`dir()` 回 None，`enroll()` 把「Warning: could not register …: 沒有 HOME」寫到 stderr；deploy 的 `--version` 以 `2>&1` 合併輸出，第一行即警告，`ommd_version.py check` 不符。stdout 的版號本身正確（`0.0.0-main.g393ce7797 (oh my jet)`）。
**Scope:** 只修這兩點，不動 D-187 的其他保護邏輯、不改 deploy 腳本（deploy 腳本的 `2>&1` 由 coordinator 另行評估）。
- (A) `--version`、`--help` 路徑不執行 `enroll()`（這兩者立即結束、不需要工作目錄登記）。實作位置自定（例：在 `proc_privacy::start()` 前判斷，或將 enroll 移到 clap 解析之後、子命令分派之前；只要 `--version`／`--help` 不登記）。
- (B) 沒有 HOME 時 `enroll()` 不印 Warning（無 HOME 即無登記目錄，清理工具本來也找不到；這是預期環境，不是錯誤）。有 HOME 但寫入失敗的 Warning 保留。
- 不改 `active_registry.rs` 的登記格式、不改 `on_enter` 行為、不改 0700／0600 與 masking。
**Acceptance Criteria:**
1. `env -i PATH=/usr/bin:/bin <ommd> --version` 的 stderr 為空、stdout 恰一行 `<版號> (oh my jet)`、exit 0（HOME 未設）。
2. 同上但 HOME 已設：stderr 為空。`--help` 同樣 stderr 為空、exit 0。
3. 以 deploy 同一條 bwrap 指令實跑（見 Steps 5）的合併輸出（2>&1）只剩一行版號。
4. 新增測試（放 `oh-my-moda/crates/oh-my-moda-cli/tests/` 下新檔，例 `d187_version_quiet.rs`；測試內 `env_remove("HOME")`，斷言 stderr 空、stdout 一行）。實作檔不放測試。
5. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 在 worktree 的 oh-my-moda/ 都通過，貼最後的 test result 行。
**Artifact Location:** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463`（分支 `D-187-fix-version-stderr-swe-20262463`，從 main f86d6e232 開）；程式碼路徑 `/home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463/oh-my-moda/crates/oh-my-moda-cli/src/`（`main.rs`、`proc_privacy.rs`、`active_registry.rs`）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463/oh-my-moda/crates/oh-my-moda-cli/src/proc_privacy.rs（全檔）
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463/oh-my-moda/crates/oh-my-moda-cli/src/main.rs offset 100 limit 20
3. Read /home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463/oh-my-moda/crates/oh-my-moda-cli/src/active_registry.rs offset 120 limit 35
4. Edit 上述 main.rs 或 proc_privacy.rs（擇一位置實作 A、B；old_string 從步驟 1～3 的 Read 輸出逐字複製）。Bash 先在 worktree 內執行 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，貼 test result 行。
5. 重現：Bash 於 `/home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463/oh-my-moda` 執行 `cargo build -p oh-my-moda-cli`，再以 `B=$(pwd)/target/debug/ommd`（若 target 路徑不同，以 `cargo metadata` 查）執行 `env -i PATH=/usr/bin:/bin bwrap --unshare-all --die-with-parent --ro-bind /usr /usr --ro-bind /lib /lib --ro-bind /lib64 /lib64 --ro-bind "$B" /ommd --tmpfs /tmp /ommd --version 2>&1 </dev/null`，貼真實輸出（須只有一行版號）。
6. 測試新增於 `oh-my-moda/crates/oh-my-moda-cli/tests/d187_version_quiet.rs`；Bash 執行 `cargo test -p oh-my-moda-cli --test d187_version_quiet`，貼 test result 行。
7. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463 commit -m "D-187-fix-version-stderr: --version/--help 不登記工作目錄；無 HOME 不印警告" -- <實際改的檔案絕對路徑…>`（新檔先 `git -C <worktree> add -- <新檔絕對路徑>`），貼真實輸出。commit 結尾加 `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`。
8. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187-fix-version-stderr 2>&1 | tail -3`，貼真實輸出。PR 說明首行寫「修正 D-187 合入後的部署回歸（main 393ce77 deploy FAIL）」，並附步驟 5 的 bwrap 輸出。
**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）。不 deploy、不執行 `scripts/deploy-ommd.sh`、不改 `~/.cargo/bin/ommd`。不 prompt 自己。Received 回覆附 worktree 路徑與分支名。
