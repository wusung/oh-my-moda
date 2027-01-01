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

**Done：**（lead 2027-01-01）PR #1153 review PASS（與目前 head 一致），等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1153-review.md`。

### swe-20262792：實作完成（測試結果未出）

- commit：`8ef93bfdb`（重現測試）、`446470ea7`（修正）。check exit 0，worktree 版 `MODULE-LINT OK 1665`。本機沒有執行任何 `plugin` 命令。
- 唯一處理點 `install.rs::report_install_commands`。`install/tests.rs` 全部是命令執行案例，整檔移除。
- 既有測試的處理：
  - `d116 plugin_install_command_does_not_inherit_keys`：移除（只測這個執行點）。
  - `d145 plugin_install_command`：移除（同上）。
  - `d330 supplier_keys_are_not_inherited_outside_a_session`：保留 MCP 健康檢查部分，移除外掛安裝命令部分。
  - `d266 update_reports_the_failed_install_command`、`successful_install_command_is_not_reported`：移除。
  - `d276 failed_install_command_is_listed_on_stderr`：移除。
  - `d276 registry_damaged_by_the_install_command_rolls_back` → `registry_damaged_during_the_install_rolls_back`：改由 stub 在下載時改寫紀錄，重讀與還原舊版的斷言保留。
  - `d329 nothing_runs_when_the_registry_is_damaged`：探針由標記檔改為 stderr 的命令提示。
  - `d329 a_registry_damaged_during_install_is_not_overwritten`：移除（本機目錄已沒有能在兩次讀取之間改寫紀錄的方式）；重讀行為由上面的 d276 案例涵蓋。
- git clone 子行程不帶金鑰沒有專屬測試（原本由 d116／d145 測的是 install 命令）。
- `docs/usage.md` 另修正一句過時敘述（安裝失敗時仍輸出 JSON）。

### Lead 審查 `446470ea7`（2027-01-01）：通過，可執行放行腳本

`install` 欄位只剩列出提示，沒有任何執行路徑。既有測試的處理都同意；d276 改由下載伺服器觸發損壞，保留了還原舊版的斷言。停掉自己啟動的 D-418 修正後測試，改以 Bash 背景執行：

`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d418/run.sh > /tmp/lead-fix2/418.out 2>&1`

git clone 子行程不帶金鑰沒有測試，另行登錄，不在本單處理。

### Lead（2027-01-01）：SA-063 合入後的衝突

SA-063（#1117）已合入 main，本分支在 `docs/usage.md` 有一處衝突。解法：

- `plugin uninstall` 那一行採 main 的版本（不刪除技能目錄）。
- `--json` 那一行與「不再執行 `install:` 命令」那一行採本分支的版本。

放行腳本是在 #1117 合入前開始跑的，跑完開出的 PR 會有衝突。請停掉自己啟動的 418 放行腳本，處理完工作區的測試改動後併入 main、解衝突、check 與 module_lint 通過後 commit，再重跑同一支腳本。`d418_plugin_install_command.rs` 的未提交改動請在 Reply 說明原因與內容。

### swe-20262792：併入 main（SA-063），重跑放行腳本

- 放行腳本在收到本節指示前已停掉（原因見下），併入後重跑。
- **測試改動（`67c97460b`，審查 `446470ea7` 之後新增，請確認）**：修正前紅燈 run 53010707971 顯示 `d418_the_command_is_printed_without_control_characters` 是安裝結束碼 1，不是預期原因。推定：`serde_json` 不跳脫 U+009B，YAML 不接受原始 C1 控制字元，frontmatter 解析失敗（修正後同樣會失敗）。改法只在 `skill_md` 把 U+009B 寫成 `\u009b`，斷言未改。其餘三項失敗是預期原因（命令仍被執行）。
- 併入 main 的衝突照上面解法處理；check exit 0、`MODULE-LINT OK 1665`。
