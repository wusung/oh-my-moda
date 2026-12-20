**Task ID:** D-092
**PR:** #529 https://github.com/wusung/oh-my-moda/pull/529
**分支：** D-092-swe-20262051
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-092-swe-20262051
**Head：** d09831bcecfb846749e93b6b5b2f9828aa13eeef
**標題：** D-092: 已安裝並啟用的外掛在新會話自動載入
**開立：** task_pr.py 2026-12-20 22:58:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-092
**分支：** D-092-swe-20262051
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-092-swe-20262051

## 本次（swe-20262056，修正 CI FAIL run 50624187015）
退回檔推測「測試編譯失敗」；實查 nextest Summary 為 `1780 tests run: 1773 passed, 7 failed`，**沒有編譯失敗，7 個失敗都不屬 D-092**，因此本輪不改程式，只補筆記：

| 失敗測試 | 判定 | 證據 |
|---|---|---|
| `oh-my-moda-cli::d060_max_tokens` a/b/d、`oh-my-moda-model::d060_max_tokens` f_moda×2 | main 既有失敗（D-064 後 `no model configured`），由 PR #514（D-060 Redo）負責 | main run 50639156141 同 5 個失敗；handoff/D-060-unblock-main-swe.md |
| `oh-my-moda-agent::plugin_url_test` `unreachable_host_reports_network_error`、`valid_url_downloads_and_validates` | 偶發：測試間連接埠競態（前者 bind 後 drop 的 port 被並行的後者 server 重用，前者拿到 Ok、後者連線失敗） | 兩者編號 455/458 同時失敗；本機重跑通過；本單未改 `oh-my-moda-agent` |

本單改動檔（`git diff --stat main...HEAD`）只在 `oh-my-moda-cli` 的 plugin／session_plugins／interactive／default 與新測試，與上述測試無交集。

未做（範圍外，請 lead 排單）：
- d060 ×5：等 PR #514 合入 main 後本 PR 的 CI 才會轉綠；本單不重複修。
- plugin_url_test 競態：測試檔屬 REQ-045，建議改為持有 listener 不 drop 或用不可路由位址。

## Commits
```
d09831bce D-092: 筆記記錄 CI FAIL 實查（d060 為 main 既有、plugin_url_test 為連接埠競態，皆非本單）
539c98281 D-092: 已安裝並啟用的外掛在新會話自動載入
```

## 本機驗證（本輪）
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：passed 1774、failed 7＝d060 ×5（同 main）＋`d018_input_echo` ×2（本機殼層有 `OMMD_BASE_URL`／舊版環境變數，PTY 測試連到本機 litellm；CI 上通過，本單未改）。`plugin_url_test` 本機通過。
- 與 main 無衝突（`git merge-tree --write-tree HEAD main` 成功）。

## 改動摘要（原 PR，不變）
- 新增 `crates/oh-my-moda-cli/src/session_plugins.rs`：`load_installed_plugins(agent, safe_mode, bare)` 讀 `~/.ommd/plugins/registry.json`，對 `enabled` 外掛呼叫 `Agent::load_plugin_dir`；safe mode／`--bare` 略過；registry 不存在視為空；壞檔、缺路徑、目錄不見、載入失敗只印 stderr `Warning:`；`OMMD_DEBUG=1` 印 `[debug] plugins: 已自動載入 '<name>'`。
- `InstalledPlugin` 新增 `path: Option<String>`（`serde(default)`，舊檔相容）；`plugin install` 於本機路徑與 git 安裝記錄絕對路徑，URL 安裝不記錄。
- `state::load_registry` 改用不建立目錄的 `registry_file()`。
- `commands/plugin/mod.rs`：`mod state` 改 `pub(crate)`。
- 插入點：`interactive.rs`（`--plugin-dir`／`--plugin-url` 之後）、`commands/default.rs`（`-p`）、`main.rs` `mod session_plugins;`（字母序）。

## 與交接單的差異（swe 判斷，請 lead 核可）
- registry 外掛在明確指定的 `--plugin-dir` 之後載入；技能撞名的 registry 外掛整個略過並警告（明確指定者優先，避免 `load_plugin_dir` bail 讓會話 exit 1）。
- 整合測試以 `OMMD_DEBUG=1` 載入訊息斷言（技能清單不進請求）；單元測試斷言 `agent.skill_manager` 已登記技能。
- settings 無 `enabledPlugins` 鍵，以 registry `enabled` 為準；對齊 CC 屬 D-096。

## 既有缺口（未修，供 lead 排單）
- `-p` 只驗證 `--plugin-dir`／`--plugin-url`，不載入。
- 互動 `SlashCommandHandler::handle_command` 以新 `Agent` 執行斜線命令，外掛技能在 `/skill list` 不可見。

## 驗收條件
- 已安裝且 enabled 的外掛在新會話（互動與 `-p`）自動載入；disabled 不載入；safe mode／`--bare` 不載入。
- registry 壞檔／缺路徑／目錄不見時只警告，會話照常。
- `cargo test -p oh-my-moda-cli --test d092_session_plugins` 7 passed；`--bin ommd session_plugins` 4 passed；`module_lint.py` OK。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #529 ab85bca0779d412326b6f27f00f99b830a75bfd6（pr_merge.py）
