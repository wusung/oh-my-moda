**Task ID:** D-196（規格：PreToolUse hook 的決策輸出）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** High（安全：把關 hook 失效）。
**Background:** ommd 的 PreToolUse hook 只認 `hookSpecificOutput.permissionDecision: "deny"` 與 exit 2。PM 以 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.6 實測，三版相同（探針 `/home/ubuntu/Workspace/ommd-sandbox/pa/hkdec.py`）：

| hook 輸出（exit 0） | 模式 | ommd 結果 |
|---|---|---|
| `permissionDecision: "deny"` | bypassPermissions | 擋下（對照） |
| 頂層 `decision: "block"` | bypassPermissions | 直接執行 |
| `permissionDecision: "ask"` | bypassPermissions | 直接執行 |
| `allow` 加 `updatedInput` | bypassPermissions | 執行原命令，改寫沒有生效 |
| `permissionDecision: "allow"` | `-p` 預設模式 | hook 沒有執行，命令被拒絕 |

REQ-305 的 H2、H3、H15 已有 CC 的 HTTP hook 實測；CC 文件為 https://code.claude.com/docs/en/hooks 的「PreToolUse decision control」。文件對 PreToolUse 只列 `hookSpecificOutput`，頂層 `decision` 是否支援以實測為準。

**Scope：** 以本機 CC 實測 command hook，並在 REQ-004（或你判斷更合適的既有 REQ）補 FR 與 AC，command 與 HTTP hook 共用：
1. 頂層 `decision` 的 `block`、`approve` 與其他值；與 `permissionDecision` 同時出現時以何者為準。
2. `ask`：各權限模式、`-p`、有 allow 規則時的行為。
3. `allow`：可略過哪些詢問；遇到 deny、ask 規則、managed 限制、關鍵路徑（REQ-289）時的結果。須明訂 hook 與權限判定的先後順序。
4. `updatedInput`：取代或合併；與各決策的組合；改寫後是否重新比對 deny、ask 規則與路徑限制；核准提示顯示改寫前或改寫後的參數（REQ-307 FR-307-05）；欄位名稱換算（D-183）；沒有附決策時的結果。
5. 多個 hook 同時回傳不同決策或不同 `updatedInput` 時的合併結果，與 REQ-169 FR-169-11 一致。
6. 盤點 ommd 已支援的其他事件：CC 文件列出可用頂層 `decision: "block"` 或 `hookSpecificOutput` 決策的，逐一對照 ommd 是否有效，只列表回報，不在本項擴大範圍。

**Constraints:** 安全方向的行為不得比 CC 寬；CC 與 ommd 不一致而需要例外時，寫明理由交 PM 裁決。`defer` 屬 SA-169，不在本單。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；指令用 Bash tool 實際執行並貼真實輸出；改 repo 檔用 Edit／Write；隔離 HOME、本機 stub、假金鑰；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
**Done when:** 條文與 AC 已 commit，Reply 附 CC 實測對照表、第 6 點的盤點與 commit，並通知 pm。

## Reply

