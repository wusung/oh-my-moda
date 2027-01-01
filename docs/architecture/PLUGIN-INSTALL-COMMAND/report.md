# 外掛 `install` 命令稽核

architect，2027-01-01。實測版本為部署版 `0.0.0-main.gb696c428b`，程式對照 main `7d69002d1`。所有實測都在斷網的 bwrap 沙盒內，使用假家目錄與假外掛。

## 結論

**高風險。外掛的 SKILL.md 只要寫 `install: <命令>`，`ommd plugin install` 與 `plugin update` 就會以使用者權限執行它，事前不顯示、不詢問，測過的 managed 設定都擋不住。**

Claude Code 沒有這個欄位。REQ-121 把 changelog 的「plugin's install command」理解成外掛自己宣告的命令；官方文件指的是 marketplace 項目的 `command` 來源，而且執行前要使用者同意。

**建議：移除這個執行點**，不要替它補上詢問。以後若要支援 marketplace 的 `command` 來源，另立需求，照第 4 節的規則做。

## 1. 執行時機

程式：`oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs` 的 `run_each_install_command` 與 `run_install_command`（`sh -c`）。

| 操作 | 是否執行 | 依據 |
|---|---|---|
| `plugin install <本機目錄>` | 是 | 實測 |
| `plugin install <.zip>` | 是 | 實測（本機檔）；網址下載走同一段程式，未實測 |
| `plugin install <git 位址>` | 是 | 程式；實測只用了無作用的命令 `true` |
| `plugin update`（git 來源） | 是，**新版本換了命令也直接執行** | 實測 |
| `--plugin-dir … plugin list` | 否 | 實測 |

`install <名稱>@<marketplace>` 沒有測。

## 2. 有沒有先詢問

沒有。在終端機中執行、不按任何鍵，命令也已執行，畫面只有「已驗證」「已載入」「已安裝並啟用」。

使用者事前也查不到：`plugin validate`、`install`、`details`、`list` 的輸出都沒有提到這個命令。只有命令失敗時，stderr 才會列出它。外掛 hook 則在安裝時會告知。

## 3. managed 能否停用

不能。下列每一種設定下，命令都照樣執行：

`disableAllHooks`、`allowManagedHooksOnly`、`disableSkillShellExecution`、`permissions.deny: ["Bash"]`、`sandbox.enabled` 加 `failIfUnavailable`、`strictKnownMarketplaces: []`、`--safe-mode`。

`strictKnownMarketplaces` 在 ommd 尚未實作，列在這裡只表示它目前擋不住。

其他問題：

- **逾時後仍有行程留下**：30 秒逾時只停止 `sh`，它啟動的背景行程繼續執行（實測）。
- **工作目錄是使用者當時的目錄**，不是外掛目錄（實測）。命令若寫 `npm install`，會裝進使用者的專案。
- 命令看不到 `OMMD_AUTH_TOKEN`（實測），但仍能讀取家目錄中的檔案。

## 4. Claude Code 的規則（官方文件）

| 項目 | 規則 | 文件 |
|---|---|---|
| 命令寫在哪裡 | marketplace 項目的 `source: "command"` | `plugins/marketplace-reference` |
| 執行前 | 印出命令並詢問 `Run this command now? [y/N]` | `plugins/cli-reference` |
| 沒有終端機 | 拒絕，結束碼 1；除非加 `-y` 或 `--accept-command <sha256>` | 同上 |
| 由 Claude 透過 Bash 執行 | 忽略 `-y` | 同上 |
| 更新時命令改變 | 要重新同意 | 同上 |
| 組織停用 | `disableCommandPluginSources`；沒有設定時跟隨 `allowManagedHooksOnly` | `settings-reference` |

技能的 frontmatter 欄位表沒有 `install`。

## 5. 修法

1. 刪除 `run_each_install_command`、`run_install_command`、`failed_install_commands`、`warn_failed_commands` 與所有呼叫。
2. `SkillDefinition.install` 只留作提示：外掛有這個欄位時，在 stderr 印一行「不會執行外掛宣告的 install 命令：…」，命令文字經 `printable` 處理。安裝照常完成，結束碼不變。
3. `--json` 的 `commandPrinted`、`commandFailed` 保留，固定為 `false`，欄位契約不變。
4. pm 修訂 REQ-121：命令來源改為 marketplace 的 `command` 來源，未支援前兩欄固定為 `false`；AC-121-01、03、04 隨之移到日後的需求。

**相容性**：依賴這個欄位的外掛要改由使用者自行執行命令，需寫入 changelog。本 repo 內沒有 SKILL.md 使用它。

**驗收**：第 1 節標為「是」的四列各一例，命令為建立標記檔，斷言標記檔不存在、stderr 有提示、結束碼 0。更新的例子由沒有命令的版本升到有命令的版本。

## 6. 重現

`run.sh <ommd 執行檔> out-main.gb696c428b locks ask context sources timeout`。各情境輸出在 `out-main.gb696c428b/`。
