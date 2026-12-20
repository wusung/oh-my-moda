**Task ID:** SA-134
**PR:** #479 https://github.com/wusung/oh-my-moda/pull/479
**分支：** SA-134-swe-20261939
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-134-swe-20261939
**Head：** 6fa1a7478282ecc46ce17b04ff2396753219717f
**標題：** SA-134: plugin install 支援 git 位址
**開立：** task_pr.py 2026-12-20 10:30:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
REQ-125（對齊 Claude Code 2.1.337 `/plugin install <git address>`）：`ommd plugin install` 接受 SSH／HTTPS／`owner/repo` 三種 git 位址。

## FR／NFR 對照
| 條目 | 實作（檔案:行號） | 測試 |
|---|---|---|
| FR-125-01 三種位址＋非法拒絕 | `crates/oh-my-moda-cli/src/commands/plugin/install/git_source.rs:33`（classify）、`install.rs:56,279` | `git_source::tests::{ssh_address_with_and_without_dot_git, https_address_normalizes_clone_url, shorthand_maps_to_github, malformed_addresses_rejected_with_examples}`、`sa134_plugin_install_git::malformed_address_rejected_before_network` |
| FR-125-02 clone＋註冊＋同會話載入 | `install/git_install.rs:14`（fetch_and_place）、`:92`；`install.rs` 既有 persist／load_plugin_dir | `shorthand_install_registers_and_lists_source` |
| FR-125-03 失敗不留半安裝 | `install/git_install.rs:52`（clone）、`:71`（swap_into_place，暫存在 ~/.ommd/plugins 內、失敗回復） | `clone_failure_leaves_no_partial_install`、`missing_manifest_rejected_without_partial_install` |
| FR-125-04 安裝前顯示來源；install 命令語意不變 | `install/git_install.rs:92-104`（沿用 `run_install_commands`） | `shorthand_install_registers_and_lists_source` |
| FR-125-05 list 顯示來源；update | registry `source`＝位址；`update/git.rs:23,32` | `shorthand_install_registers_and_lists_source`、`update_refetches_git_source` |
| FR-125-06 `--json` | 既有 `InstallJsonReport`，source＝位址 | `https_and_ssh_install_with_json` |
| NFR-125-01 解析先於網路、附範例 | `git_source.rs:130`（format_error） | `malformed_address_rejected_before_network` |
| NFR-125-03 只寫 ~/.ommd/plugins | `git_install.rs:14`（`~/.ommd/plugins/git/<host>/<owner>/<repo>`） | 各整合測試檢查 installed_dir |
| NFR-125-04 不回顯認證 | `git_source.rs:68`（URL 內帳號／token 拒絕且不回顯） | `credentials_in_https_not_echoed` |

## Lead 裁決（技術細節）
- `owner/repo` 固定 github.com；不支援 `#ref`（REQ 開放問題，對齊 Claude Code changelog）。
- 既有來源優先：已存在本機路徑、`.zip` 或非 `<owner>/<repo>` 形狀的 http(s) URL、不含 `/` 的名稱（marketplace）行為不變。
- 範圍：ommd 目前沒有互動 `/plugin` 斜線命令，本 PR 只做 CLI；互動入口需另開單。已安裝外掛於新會話自動載入屬既有缺口（非 git 特有），未在本 PR 處理。

## 驗證
- `cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast`：EXIT 0，103 組 test result 全部 ok。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 380。
- 整合測試以 tempdir bare repo＋`GIT_CONFIG_COUNT` insteadOf 改寫 github.com，假 HOME，不連外網。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #479 cf0d8d44ee264e484cc6259e90dd4e52ba143dff（pr_merge.py）
