**Task ID:** D-092
**PR:** #529 https://github.com/wusung/oh-my-moda/pull/529
**分支：** D-092-swe-20262051
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-092-swe-20262051
**Head：** 539c98281a27ea61661fe0aa3393befa8b245b17
**標題：** D-092: 已安裝並啟用的外掛在新會話自動載入
**開立：** task_pr.py 2026-12-20 20:18:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 改動摘要
- 新增 `crates/oh-my-moda-cli/src/session_plugins.rs`：`load_installed_plugins(agent, safe_mode, bare)` 讀 `~/.ommd/plugins/registry.json`，對 `enabled` 外掛呼叫 `Agent::load_plugin_dir`。
  - safe mode／`--bare` 略過。
  - registry 不存在視為空；壞檔、缺路徑、目錄不見、載入失敗都只印 stderr `Warning:`，會話照常。
  - `OMMD_DEBUG=1` 時印 `[debug] plugins: 已自動載入 '<name>'`。
- registry 原本沒有安裝路徑（本機路徑安裝的 `source` 只存 `"default"`），所以 `InstalledPlugin` 新增 `path: Option<String>`（`serde(default)`，舊檔相容）。`plugin install` 在本機路徑與 git 安裝時記錄絕對路徑；URL 安裝的下載檔是暫存檔，不記錄。
- `state::load_registry` 改用不建立目錄的 `registry_file()`，避免會話啟動時在 HOME 寫入。
- `commands/plugin/mod.rs`：`mod state` 改為 `pub(crate)`，共用 `load_registry`。

## 插入點
- 互動：`interactive.rs:170`，在 `--plugin-dir`／`--plugin-url` 載入之後；函式淨增 0 行（合併同區塊兩行註解），檔案仍為 792 行。
- `-p`：`commands/default.rs:148`，與 `set_forward_subagent_text` 同一行（函式在 module baseline 上限，不能淨增行）。
- `main.rs`：`mod session_plugins;`，依字母序放在 `session_helpers` 之後。

## 與交接單的差異（swe 判斷，請 lead 核可）
- **載入順序**：`load_plugin_dir` 遇到同名技能會 bail，registry 若先載，`--plugin-dir` 撞名就會 exit 1。所以 registry 改在明確指定者**之後**載入；技能撞名的 registry 外掛整個略過並警告，達到「明確指定者優先」。
- **整合測試的斷言**：ommd 目前不把技能清單送進請求（system prompt 無技能區塊，`-p` 不處理斜線命令），請求內容無法反映外掛技能。整合測試改以 `OMMD_DEBUG=1` 的載入訊息斷言；單元測試直接斷言 `agent.skill_manager` 已登記技能。

## enabledPlugins 與 registry
- settings 目前**沒有 `enabledPlugins` 鍵**（`rg -i enabledPlugins` 無結果），所以以 registry 的 `enabled` 為準。對齊 CC 的 `enabledPlugins` 屬 settings 範圍（D-096），本單不擴大。
- `pluginRedirects` 只在 `plugin` 子命令套用並寫回；會話啟動只讀不寫。

## 既有缺口（未修，供 lead 排單）
- `-p` 只驗證 `--plugin-dir`／`--plugin-url`，不載入（`commands/default.rs:39-66`）。
- 互動 `SlashCommandHandler::handle_command` 用新的 `Agent` 執行斜線命令，不帶入 `skill_manager`，外掛技能在 `/skill list`／`/skill <name>` 不可見（`--plugin-dir` 同樣受影響）。

## 測試
- `cargo test -p oh-my-moda-cli --test d092_session_plugins`：7 passed（enabled 載入、`plugin install` 後新會話載入、disabled、safe mode、`--bare`、壞 registry、目錄不見）。
- `cargo test -p oh-my-moda-cli --bin ommd session_plugins`：4 passed。
- 互動實測：假 HOME＋`OMMD_DEBUG=1 ommd --interactive </dev/null`，stderr 有 `[debug] plugins: 已自動載入 'd092-plugin'（1 個元件，…）`。
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：passed 1776、failed 5，失敗全在 `d060_max_tokens`（cli 3：`a_cli_default_is_32000`、`b_cli_claude_code_max_output_tokens`、`d_cli_flag_wins_over_both_env_vars`；model 2：`f_moda_default_is_32000`、`f_moda_claude_code_max_output_tokens_used`）。原因是 `no model configured`：測試沒設 `OMMD_MODEL`（D-064 後必填）。`oh-my-moda-model` crate 本單未改動，與本變更無關。
- `python3 scripts/py/module_lint.py`：`MODULE-LINT OK 465`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
