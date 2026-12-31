# REQ-402：MCP 工具標記 `requiresUserInteraction` 時每次都要人核准（SA-416）

## 功能描述

MCP server 在 `tools/list` 的工具項目設 `_meta["anthropic/requiresUserInteraction"]: true`，表示「核准本身就是目的」（授權、同意類工具）。任何自動放行都不得略過人的核准。

## 現況（ommd 部署版實測，2026-12-31）

輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-415/out/om-bin.txt`。帶標記的工具在下列情況全部直接執行：allow 規則搭配 `default`／`acceptEdits`／`bypassPermissions`／`dontAsk`、`PreToolUse` hook 回 `allow`、`--permission-prompt-tool` 回 `allow`。讀碼：`oh-my-moda-mcp` 沒有讀工具的 `_meta`。

## Claude Code 行為（2.1.358）

來源：https://code.claude.com/docs/en/mcp#require-approval-for-a-specific-tool 、https://code.claude.com/docs/en/hooks ；實測 `sa-415/out/cc-bin.txt`。

- 只有 JSON 布林 `true` 生效；字串 `"true"` 無效〔文、實〕。
- 每次呼叫都顯示權限詢問，`acceptEdits`、`auto`、`bypassPermissions` 也一樣；詢問不提供「不再詢問」；命中的 allow 規則不能略過〔文；`default`、`acceptEdits`、`bypassPermissions` 的 `-p` 實測都被拒〕。
- `dontAsk`，或 `-p` 沒有回答者 → 拒絕〔文、實〕。
- `-p` 搭配 `--permission-prompt-tool`：工具回 `allow` 仍轉為拒絕，訊息 `MCP tool requires user interaction; not supported via --permission-prompt-tool`〔文、實〕。
- `PreToolUse` hook 回 `allow`（有無 `updatedInput`）不能略過詢問〔文、實〕。
- Agent SDK 的 `canUseTool` 回呼收得到並可核准；Remote Control 與 SDK 應用不提供一鍵核准〔文〕。
- 同一 server 的其他工具照常〔文、實〕。

## 使用者故事

作為接了授權類 MCP server 的使用者，即使開著 bypass，我也要親自看到每一次授權並回答。

## 功能需求

- FR-402-01：讀取 `tools/list` 每個工具的 `_meta["anthropic/requiresUserInteraction"]`，僅布林 `true` 視為標記。重新列出工具後以最新值為準。
- FR-402-02：標記的工具每次呼叫都詢問。allow 規則、任何權限模式、`PreToolUse`／`PermissionRequest` hook 的允許、先前的「本次 session 允許」、auto 分類器都不能略過。
- FR-402-03：`deny` 規則與 hook 的拒絕照常優先，不因此改成詢問。
- FR-402-04：詢問畫面沒有「不再詢問」類選項。
- FR-402-05：`dontAsk`、`-p` 無回答者、背景子代理無法詢問時：拒絕，不執行。
- FR-402-06：`--permission-prompt-tool` 回 `allow` → 拒絕，訊息如上。回 `deny` 照常。
- FR-402-07：stream-json 的 `control_request`（`can_use_tool`）照常送給呼叫端，呼叫端的 `allow` 有效。（PM 2026-12-31：ommd 尚未實作 `can_use_tool`，本項現階段不適用，缺口登錄為 D-364。`--permission-prompt-tool` 本身帶標記時拒絕；本機主控台核准者視為人工核准。）
- FR-402-08：遠端或行動端的一鍵核准不適用於標記的工具。
- FR-402-09：子代理與 `-p` 的工具呼叫同樣適用。

## 非功能需求

- NFR-402-01：標記讀取失敗或型別不符時按未標記處理，不得讓整個 server 無法使用。

## 驗收條件

stub 與假 MCP server（被呼叫時寫紀錄）。

- AC-402-01：`-p`，allow 規則含該工具，`default`、`acceptEdits`、`bypassPermissions`、`dontAsk` 各一次 → 四次都被拒、server 沒有紀錄。對照：同設定呼叫未標記的工具 → 有紀錄。
- AC-402-02：`_meta` 為字串 `"true"` → 照一般規則執行。
- AC-402-03：`PreToolUse` hook 回 `allow` → 仍被拒。
- AC-402-04：`--permission-prompt-tool` 回 `allow` → 被拒，訊息含 `requires user interaction`，標記工具沒有紀錄。對照：未標記工具 → 有紀錄。
- AC-402-05：互動 PTY，`bypassPermissions` 加 allow 規則 → 出現詢問，沒有「不再詢問」選項；選允許 → 執行一次；再呼叫一次 → 再次詢問。

## 相依

REQ-152、REQ-066。

## 開放問題

- 互動畫面與 `auto` 模式本次未實測，依官方文件寫。

## 變更紀錄

- 2026-12-31：初版（SA-416；CC 2.1.358 與 ommd 部署版 `-p` 實測）。
