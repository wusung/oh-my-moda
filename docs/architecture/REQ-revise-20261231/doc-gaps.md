# 官方文件逐頁比對：沒有 REQ 也沒有 backlog 代號的項目

日期：2026-12-31。比對基準：main。來源：`https://code.claude.com/docs/en/<頁名>`（同日下載）。
判定「未立案」的方式：以關鍵詞查 `docs/requirements/sa/REQ-*.md` 與 `backlog.md`。只在總表（REQ-296、README）被列名的不算立案。
「ommd 現況」只讀程式與搜尋，沒有實跑；「搜尋不到」不等於確認沒有。

## 中（影響安全或會讓請求失敗）

| # | 項目 | 官方原句 | ommd 現況 |
|---|---|---|---|
| G1 | MCP 工具標記 `_meta["anthropic/requiresUserInteraction"]` | 「Claude Code shows that tool's permission prompt on every call … even in `acceptEdits`, `auto`, and `bypassPermissions`」，allow 規則也不能略過（mcp「Require approval for a specific tool」） | `tool/mcp`、`oh-my-moda-mcp` 搜尋不到；伺服器要求人工核准的工具會照一般規則放行 |
| G2 | 參數比對規則 `Tool(param:value)` | 「write a deny or ask rule as `Tool(param:value)`」（permissions「Match by input parameter」） | 讀碼：樣式一律拿主參數比對（`oh-my-moda-config/src/permission_rules.rs` 的 `applies`），`Agent(model:opus)` 之類的 deny 不會命中，也沒有警告 |
| G3 | MCP 工具 schema 與名稱相容 | 頂層 `anyOf`／`oneOf`／`allOf` 會攤平後送出；完整名稱超過 128 字元的工具不送出，「The Claude API rejects a request that includes such a tool」（mcp 同名各節） | 搜尋不到兩種處理；一個這樣的工具會讓整個模型請求 400 |
| G4 | 子代理回報掃描 | 「Claude Code scans each subagent's final report before Claude reads it」：模仿系統標籤的文字加反斜線與標記行（sub-agents「Subagent output scanning」） | 沒有條文；未見實作 |
| G5 | 同時執行的子代理上限 | 記憶體大於 4 GB 為 64，否則 32（sub-agents「Concurrent subagent limit」） | `oh-my-moda-agent/src` 搜尋不到上限 |
| G6 | 長時間 MCP 呼叫自動轉背景 | 「runs past two minutes moves to a background task」，`CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS`（mcp「Automatic backgrounding of long tool calls」） | 沒有條文、搜尋不到 |
| G7 | `/cd` 與 `Cd(<path>)` 規則 | 「`Cd` rules control which directories the `/cd` command can move the session to」（permissions「Cd」、commands） | `/cd` 列在不支援清單（`registry/unsupported.rs`）；REQ-117 寫「併入日後的 `/cd` 需求」，但沒有該需求 |

## 低

| # | 項目 | 依據 | 備註 |
|---|---|---|---|
| G8 | `/background [prompt]`（把目前會話轉到背景） | commands | 不支援清單；`--bg` 已有，斜線命令沒有代號 |
| G9 | `--append-subagent-system-prompt[-file]` | cli-reference | REQ-030 OQ-5 寫「另開 REQ」，一直沒開 |
| G10 | 一則訊息疊加多個技能 | skills「Stack several skills in one message」（第一個加最多 5 個） | REQ-302 明列範圍外，沒有後續代號 |
| G11 | `CLAUDE_CODE_SUBAGENT_MODEL`、`…_FORCE` | sub-agents「Run every subagent on one model」 | REQ-175、158、160 只在優先序中提到，沒有實作條文；程式搜尋不到 |
| G12 | `--maintenance`（觸發 `Setup` hook 的 `maintenance`） | cli-reference | 建議併入 SA-414（`Setup` 事件） |
| G13 | 子代理遇 API 錯誤時的回報 | sub-agents「API errors in subagents」 | 只確認沒有條文；行為未比對 |

## 建議列不適用（需 pm 確認）

- `/restart`：官方寫需要 Pro／Max／Ultra 與原生安裝的更新流程。
- `/big-bets`、`claude self-hosted-runner`：雲端會話。
- `claude daemon logs/run/status/stop`：ommd 沒有常駐 supervisor（REQ-329 只提到 `daemon status`）。
- `--enable-auto-mode`（官方已移除）、`--remote`（`--cloud` 的舊別名）、`/continue`（`/resume` 別名）。

## 比對範圍

| 頁面 | 方式 |
|---|---|
| settings-reference | 265 個鍵以名稱比對。2026-12-26 巡檢已逐鍵判定（README），本次沒有新的未判定鍵。鍵的行為細節沒有比對 |
| cli-reference | 旗標 83、子命令 31，以名稱比對 |
| commands | 132 個命令以名稱比對 |
| permissions、mcp、sub-agents、skills | 看章節標題，對可疑章節抽關鍵詞查；**沒有逐段閱讀**，已有 REQ 的章節沒有核對內容是否一致 |

沒有比對：hooks（另有 SA-413、414）、env-vars、其他未列在任務中的頁面。
