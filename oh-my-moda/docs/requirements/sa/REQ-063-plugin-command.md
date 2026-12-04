# 功能說明
`claude plugin`（別名 `claude plugins`）子命令提供完整的外掛（plugin）生命週期管理：安裝、更新、移除、啟用／停用、列舉、驗證、設定、建立 scaffold、市場（marketplace）管理，以及外掛自帶的測試與評估（eval）執行。與 `--plugin-dir`／`--plugin-url`（單次會話載入，見 REQ-044-plugin-dir、REQ-045-plugin-url）不同，`plugin` 子命令管理的是**持久安裝**的外掛。

# Claude Code 行為（來源）
基於 `claude plugin --help` 顯示的子命令（原文）：
- `configure <plugin>`：Show a plugin's options and which are unset, or save values from stdin with `--values-stdin`。
- `details <name>`：Show a plugin's component inventory and projected token cost。
- `disable [plugin]`：Disable an enabled plugin。
- `enable <plugin>`：Enable a disabled plugin。
- `eval [options] [target]`：Run eval cases（`<eval dir>/**/case.yaml` 或 `prompt.md` + `graders/*.md`）against a plugin；target 可以是路徑、外掛名稱或 `plugin@marketplace`；並附 no-plugin baseline arm；對不受信任的外掛目錄首次執行會先要求確認（`--trust-plugin` 可代答，用於 CI）。
- `init|new [options] <name>`：Scaffold a new plugin at `~/.claude/skills/<name>/`（下次會話自動以 `<name>@skills-dir` 載入）。
- `install|i [options] <plugin>`：Install a plugin from available marketplaces（可用 `plugin@marketplace` 指定來源市場）。
- `list [options]`：List installed plugins。
- `marketplace`：Manage Claude Code marketplaces。
- `prune|autoremove [options]`：Remove auto-installed dependencies that are no longer needed。
- `restore-set-aside [options] <plugin>`：把因組織宣告的 marketplace 取代另一來源而「擱置」的外掛，取回其 options 與 secrets。
- `tag [options] [path]`：Create a `{name}--v{version}` git tag for a plugin release，並驗證 plugin.json 與所在 marketplace 條目一致。
- `test [dir]`：Run a mod's tests。
- `uninstall|remove [options] <plugin>`：Uninstall an installed plugin。
- `update [options] <plugin>`：Update a plugin to the latest version（重新啟動後生效）。
- `validate [options] <path>`：Validate a plugin or marketplace manifest，或目錄中的 skills、agents、commands。

以上輸出即為本需求之行為來源{: .claude-help}。

# 使用者故事
作為開發者或團隊管理者，我希望以單一命令完成外掛的安裝、更新、停用、驗證與發佈檢查，使外掛的全生命週期可在 CI/CD 與日常終端中一致化執行，而不必手動管理 `~/.claude/skills` 目錄或 marketplace 來源。

# 功能需求 (FR)
- FR-063-01：`ommd plugin install <plugin>[@marketplace]` 必須能從可用 marketplace 安裝外掛；失敗時輸出可機器解析的錯誤並以非零退出碼結束。
- FR-063-02：`ommd plugin list` 必須列出已安裝外掛及其版本、啟用狀態與來源；支援機器可解析輸出（如 `--json`）。
- FR-063-03：`ommd plugin enable <plugin>` / `ommd plugin disable [plugin]` 必須切換外掛啟用狀態，且對同一外掛為冪等操作。
- FR-063-04：`ommd plugin update <plugin>` 必須將外掛更新至最新版本，並提示需重新啟動後生效；`ommd plugin prune` 必須移除不再需要的自動安裝依賴。
- FR-063-05：`ommd plugin uninstall <plugin>`（別名 `remove`）必須完整移除外掛及其註冊資訊。
- FR-063-06：`ommd plugin validate <path>` 必須驗證外掛或 marketplace 清單（以及目錄內的 skills、agents、commands），失敗時列出具體錯誤位置，退出碼非零。
- FR-063-07：`ommd plugin details <name>` 必須顯示外掛的元件清單與預估 token 成本。
- FR-063-08：`ommd plugin init <name>` 必須在 `~/.claude/skills/<name>/` scaffold 新外掛，且下次會話可自動以 `<name>@skills-dir` 載入。

# 非功能需求 (NFR)
- NFR-063-01：`list`／`details` 等查詢類子命令延遲不得超過 1 秒。
- NFR-063-02：`install`／`update`／`uninstall` 失敗時必須保證不遺留半完成狀態（或提供 `prune` 可復原）。
- NFR-063-03：`eval` 必須維持「不受信任外掛先確認」的預設行為；`--trust-plugin` 僅供 CI 明確指定。
- NFR-063-04：所有子命令的錯誤輸出必須為機器可解析格式（如 `Error: <code> <message>`）。

# 驗收條件（可測試）
- AC-063-01：執行 `ommd plugin list`，退出碼 0，輸出包含已安裝外掛清單（空清單亦須正常輸出而非報錯）。
- AC-063-02：執行 `ommd plugin install <測試用 marketplace 外掛>` 成功後，`ommd plugin list` 顯示該外掛為 enabled；執行 `ommd plugin disable <name>` 後狀態變為 disabled；`enable` 後復原。
- AC-063-03：對一個含語法錯誤的 marketplace.json 執行 `ommd plugin validate <path>`，輸出錯誤位置並以非零退出碼結束。
- AC-063-04：執行 `ommd plugin init my-test-plugin` 後，目錄 `~/.claude/skills/my-test-plugin/` 存在且含合法 manifest，下次啟動可被識別。
- AC-063-05：`ommd plugin uninstall <name>` 完成後，`ommd plugin list` 不再列出該外掛，且其 skills 不再被載入。

# 相依
- 外掛清單與 marketplace 解析機制（與 `--plugin-dir`／`--plugin-url` 共用外掛載入路徑，見 REQ-044-plugin-dir、REQ-045-plugin-url）
- skills 目錄自動載入機制（`~/.claude/skills/`）
- 會話重啟機制（`update` 需重啟後生效）

# 建議里程碑
M2 — 外掛管理為生態系擴充能力，建議於技能/外掛基礎完成後實作

# 開放問題
- marketplace 的來源信任模型為何（https 憑證、簽章驗證）？
- `plugin eval` 的 eval runner 是否與 `plugin test` 共用實作？
- `restore-set-aside` 的觸發時機與 UI 呈現方式？
- `tag` 在 plugin.json 與 marketplace 條目不一致時的錯誤訊息格式？
