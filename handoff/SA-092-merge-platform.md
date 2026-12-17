**Task ID:** SA-092
**PR:** #260 https://github.com/wusung/oh-my-moda/pull/260
**分支：** SA-092-swe-20261574
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-092-swe-20261574
**Head：** 2c75859d19b6089ffd69861a71ad63052e802ab5
**標題：** SA-092: 實作 update/upgrade 子命令
**開立：** task_pr.py 2026-12-17 09:46:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
實作 `ommd update` / `ommd upgrade`（互為別名）子命令（REQ-072），於 `SA-092` 分支。

## 變更
- 新增 `crates/oh-my-moda-cli/src/commands/update.rs`：`run()` 進入點，含版本查詢（`fetch_latest`）、下載（`download_to_file`，10 秒逾時）、SHA-256 驗證（`verify_sha256`）、原子替換並保留 `.prev` 備份（`atomic_replace_with_backup`）、套件管理器偵測（`detect_install_method`）、語義化版本比較（`version_lt`）。任何失敗皆維持「完整換新或完整保留舊」，不留損毀安裝。
- 新增 `crates/oh-my-moda-cli/src/commands/update/tests.rs`：單元測試（版本比較、雜湊比對、套件管理器環境標記、原子替換備份、失敗保留原檔）。
- 註冊：`commands/mod.rs`、`args.rs`（`#[command(alias = "upgrade")]`）、`app.rs` dispatch。

## 驗收
對應 AC-072-01 ~ AC-072-05（新版可用則下載驗證替換並輸出舊→新；已是最新則訊息並退碼 0 不修改；套件管理器標記則不下載並輸出更新指令；校驗不符則非零退出且現行執行檔完好；斷網逾時後非零退出且安裝完好）。

## 驗證
- `cargo check --workspace --tests`：EXIT=0
- `cargo test --workspace --no-fail-fast`：TEST_EXIT=0（update 單元測試 5/5 通過）
- `python3 -I scripts/py/module_lint.py`：LINT_EXIT=0，MODULE-LINT OK，未引入新違規

## 分支
SA-092-swe-20261574（commit 2c75859d）

**已合入：** PR #260 5d9b89e110a00c2e004466ecf54da1672467ff36（pr_merge.py）
