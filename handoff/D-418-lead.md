# D-418：外掛 SKILL.md 的 install 命令不再執行（High，安全）

- **Task ID**：D-418
- **執行者：swe-20262792**
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-418-swe-20262792`（分支 `D-418-swe-20262792`，從 main 分出）
- 先讀：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/PLUGIN-INSTALL-COMMAND/report.md`（第 1、5 節）、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-121（pm 已修訂）

## 問題

外掛的 SKILL.md 寫 `install: <命令>`，`ommd plugin install` 與 `plugin update` 就直接以 `sh -c` 執行，不顯示、不詢問，managed 設定也擋不住。Claude Code 沒有這個欄位。

## 做法

1. `crates/oh-my-moda-cli/src/commands/plugin/install.rs`：刪除 `run_each_install_command`、`run_install_command`、`warn_failed_commands` 與逾時常數；`install/git_install.rs` 刪除 `failed_install_commands`；`update/git.rs` 移除呼叫。
2. 改為一個共用函式：任何技能有 `install` 欄位時，在 stderr 印一行「不會執行外掛宣告的 install 命令：<命令>」。命令文字用既有的 `printable` 處理控制字元。本機目錄、zip、網址、git 安裝與 `plugin update` 都要經過它。
3. 安裝照常完成，結束碼不變。`--json` 的 `commandPrinted`、`commandFailed` 保留，固定為 `false`；提示只寫 stderr，stdout 仍是單一 JSON。
4. `install/tests.rs` 中測試執行命令的案例隨函式移除。其他測試若用 `install:` 當探針（請查 `d116_subprocess_env.rs`、`d145_env_children.rs`、`d330_repo_limits.rs`、`d276_plugin_archive.rs`），逐一確認原本要保護的行為：行為仍存在的改用其他子行程當探針，只有測這個執行點的才移除，並在 Reply 列出每一個的處理。
5. `docs/usage.md` 與 `docs/notes/swe/D-418.md`：說明不再執行，使用者需自行執行提示中的命令（標「v0.12.0 起，尚未出版」）。

## 必過測試（`crates/oh-my-moda-cli/tests/it/d418_plugin_install_command.rs`，登記 main.rs）

命令一律是在暫存目錄建立標記檔，HOME 隔離。

| 情境 | 斷言 |
|---|---|
| 本機目錄、zip 檔、git 來源各裝一次 | 標記檔不存在、stderr 有提示與命令、結束碼 0、外掛已安裝 |
| `plugin update`：由沒有命令的版本升到有命令的版本 | 同上，且版本已更新 |
| `--json` 安裝 | stdout 是單一 JSON，兩欄皆為 `false` |
| 對照：沒有 `install` 欄位 | 沒有提示 |
| 命令含控制字元 | stderr 不含原始控制字元 |

先 commit 測試並取得修正前的失敗結果（標記檔存在），再改程式。這項測試只在 GitHub Actions 執行。

## 步驟與限制

與 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-lead.md` 相同。check 用 `-p oh-my-moda-cli --tests`。不在本機執行 `ommd plugin install`／`update`／`uninstall`。#1117（SA-063）也改 `install.rs` 與 `main.rs`，它先合入時併 main，兩邊的改動都保留。
完成後在本單寫 Reply 並通知 lead（`wD:pT`）審查；PR 由 lead 的放行腳本開。

## Reply
