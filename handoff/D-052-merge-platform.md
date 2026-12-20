**Task ID:** D-052
**PR:** #484 https://github.com/wusung/oh-my-moda/pull/484
**分支：** D-052-swe-20261948
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-052-swe-20261948
**Head：** 02cc19500f0c50dc0bd89b5d05faa7b9dcf3e9d6
**標題：** D-052: session 啟動依 scope 載入 MCP 設定並處理專案核准
**開立：** task_pr.py 2026-12-20 11:07:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 修法
- `resolve_mcp_config()`（setup.rs）原本只讀 `--mcp-config`。現改為在非 strict 模式合併 local／project／user scope，載入邏輯在新檔 `commands/mcp/session_load.rs`；setup.rs 只加呼叫。
- 同名 server 優先序：local > project > user（對齊 Claude Code）；`--mcp-config` 的同名條目再覆蓋 scope。
- `--strict-mcp-config`：只用旗標檔，不載入任何 scope。
- `deniedMcpServers`（REQ-115）對所有 scope 生效，被隱藏的 server 不詢問核准。
- 專案 `.mcp.json` 核准順序（新模組 `oh_my_moda_config::mcpjson_choices`）：`disabledMcpjsonServers` > `enableAllProjectMcpServers`／`enabledMcpjsonServers` > 條目上已存的選擇（`approved`／新增欄位 `rejected`）。
  - 互動模式（未帶子命令、非 `-p`、stdin 是 TTY）：逐一詢問 `[y] 使用此伺服器 / [a] 使用本專案所有 .mcp.json 伺服器 / [N] 不使用`，答案寫回 `.mcp.json`，與 `reset-project-choices` 讀寫同一處。`reset-project-choices` 改為一併清除 `rejected`。
  - `-p`：不詢問、不載入，stderr 印一行提示。
  - 子命令（如 `ommd mcp list`）：不詢問，也不印提示。
- 修正：`-p` 原本呼叫 `resolve_mcp_config` 兩次（app.rs 與 default.rs），會讓提示印兩次；已移除 default.rs 的重複呼叫。

## scope 位置（沿用 D-053 現行實作）
| scope | 位置 |
|---|---|
| local | `~/.ommd.json` → `projects.<cwd 絕對路徑>.mcpServers` |
| project | `<cwd>/.mcp.json` |
| user | `~/.claude/mcp.json`（D-053 `config_path_for_scope(User)`；本單未新增位置） |

## 測試
- `crates/oh-my-moda-cli/tests/d052_mcp_session_load.rs`：用沙盒 HOME、暫存 cwd、`oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py`（stdio）與 127.0.0.1 stub 模型。以 spawn log 存在且沒有拒絕訊息判定 server 已載入。
  - (a) `ommd mcp add`（local）後，`-p` session 能呼叫該 server。
  - (b) `enabledMcpjsonServers` 核准的 server 會載入；未核准的不載入、不啟動，只印一行提示，且不寫入選擇。
  - (c) `--strict-mcp-config` 只用旗標檔；非 strict 時旗標與 scope 合併。
  - (d) `deniedMcpServers` 擋下 local 與 project 的 server。
  - (e) 同名時 local 勝過 project。
- 單元測試：`session_load/tests.rs` 覆蓋核准決策、回答解析、互動寫回、全部核准、Skip 模式不寫回；`mcpjson_choices/tests.rs` 覆蓋層級合併。
- 本機：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 只有 `d018_input_echo` 2 項在平行執行時失敗（已知 pty 干擾），單獨重跑 4/4 通過；`module_lint` OK（396），基準已下修：`default.rs::run` 287→286，同一次寫入也把 `loop_.rs` 1278→1269（不是本 PR 的改動，只下修基準）。

## 舊碼 FAIL 證據
把 `setup.rs` 換回 HEAD（12b5305c7）版本跑本測試檔：5/5 FAIL。(a) 失敗於 `server 'loc' refused`（舊碼回「MCP server 'loc' is not configured」）。還原後 5/5 PASS。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #484 ee948ff9ecf0a185c4b7423fb26935e3467cdcc7（pr_merge.py）
