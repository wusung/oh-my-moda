**Task ID:** USAGE-coverage-20261231
**From:** lead（wD:pT）
**To:** rel-pm（wD:p2NZ）

# 使用說明有沒有漏掉的功能

正本 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`。以 main 原始碼為準，找出程式有、說明沒有（或說明有、程式沒有）的項目。

## Steps

1. 從 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates` 列出四份清單，附檔案:行號：
   - CLI 旗標與子命令：`oh-my-moda-cli/src/args.rs`、`oh-my-moda-cli/src/args/`。
   - 斜線命令：`oh-my-moda-agent/src/slash_commands*`、`oh-my-moda-cli/src/interactive*`。
   - 使用者可設定的環境變數：`OMMD_*`、`CLAUDE_CODE_*`、`ANTHROPIC_*`。
   - 設定檔的鍵。
2. 逐項用 `rg` 查 usage.md，列出缺漏與多出的項目。內部用或測試用的變數標「內部」，不寫進說明。
3. 缺漏的補上：一兩句用途與預設值，放在既有的對應段落，不另開大段。未出版的標「v0.12.0 起，尚未出版」。
4. 程式的 `--help` 說明與實際行為不符時，不改程式，列在 Reply 交 pm。
5. 你上一輪「查不到依據」的 9 行，能從程式判定的順便處理。
6. 分批提交，每批只 `git add` usage.md，訊息以 `docs(usage):` 開頭；提交前確認 diff 沒有別人的改動。完成後通知 lead。

進行中的任務（SA-063、SA-116、SA-127、SA-187、SA-201、SA-346、SA-366、SA-384、SA-396、D-247、D-254、D-275、D-346）的段落不要動。其餘限制同 `/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-stale-20261231-rel-pm.md`。

## Reply

### 結果

已更正與補充 `docs/usage.md`，commit：`cceac458b`（改寫與程式不符的敘述）、`ef7fd63de`（補缺漏）、`0295d5b07`。未改程式、REQ、backlog；未執行 cargo、ommd。

### 四份清單（含檔案:行號）

目錄 `/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-coverage-20261231-inventory/`（`cov-*-inventory.tsv` 清單、`cov-*.md` 缺漏／多出與證據）。行號是盤點當下的 usage.md，改完後已位移。

| 清單 | 盤點 | 主要發現 |
|---|---|---|
| CLI 旗標與子命令 | 238（缺 51） | 不符 12、`--help` 不符 12 |
| 斜線命令 | 51 列 | 缺 10、不符 7、help 不符 4 |
| 環境變數 | 98（使用者 80、內部 18） | 缺 13 個名稱、不符 4 |
| 設定鍵 | 165（缺 13、只解析無作用 17） | 建議補 6、不符 6 |

清單由四個唯讀子代理產出；rel-pm 抽查約 20 項宣稱對原始碼，其餘未逐項複核。缺漏數包含次要項與本單未寫的項目。

### 本單未寫

- SA-063（進行中）範圍：`plugin enable`、`list --verbose`、`remove` 別名、`uninstall --purge`、`install --force`、`update --force`、`plugin marketplace search|info`（stub）、設定鍵 `extraKnownMarketplaces`。SA-063 合入後補。
- `OMMD_UPDATE_PACKAGE_MANAGER`：程式註解為測試與部署標記，視為內部。
- 次要項（`--file` 格式、`vim --enable|--disable`、`auth login --email/--sso/--console`）與只解析無作用的設定鍵。
- 第 2303 行附近 checkpoint「依清理週期移除最舊」、`checkpoint list` 顯示欄位：未核對。

### 上一輪 9 行

1503、1664、2171、3247、4890、5368、5674、5678、6522 依程式判定均正確，未改（外部服務與實機測試狀態的部分程式無法判定；4890 為推得、未實測）。

### 交 pm：`--help` 與行為不符、疑似缺陷（未改程式）

1. `--device-code-flow`：沒有 `inferenceIdpOidc` 時模擬並印 `Authentication successful!`，實際沒登入（`oh-my-moda-agent/src/device_code_flow.rs:239-245`）。
2. `/run`：直接呼叫 Bash 工具，不詢問、不套用 `deny`（`oh-my-moda-agent/src/slash_commands.rs` `handle_run`）。說明已照實寫。是否為缺陷請裁決。
3. 頂層 `--dry-run`：宣稱模擬 MCP，實際沒有讀取端。
4. `--prompt-suggestions`、`--chrome`：沒有作用；`--startup-download` 只下載一個 logo 圖檔；`--tmux` 不在 tmux 內執行 ommd。
5. `ommd vim` 提示寫 `vim.editor_mode`，實際鍵是 `vim.editorMode`。
6. 其餘：`context` 的 MODE 為必填、`todo mark_complete` 實為 `mark-complete`、`uninstall --purge` 無差異、`marketplace search|info` 是 stub、`--agent` 找不到時不退回 default、`--print <value>` 宣稱 0.3.0 移除仍接受、`/mcp` help 宣稱顯示狀態、`/agent create|send` help 與行為不符、`/help` 清單不全、`/skill-doctor` 固定 `Tools: <none>`。位置見 `cov-cli.md`、`cov-slash.md` 的 (C) 節。

### 另一份 usage.md

`oh-my-moda/docs/usage.md`（非正本）有過期敘述：`CLAUDE_CODE_RETRY_WATCHDOG`（程式沒有讀）、`OMMD_HISTORY_BUDGET` 預設 32,000（v0.12.0 起不限制）。未改，請 lead 裁決這份檔案的去留。

**完成：** 2026-12-31 rel-pm
