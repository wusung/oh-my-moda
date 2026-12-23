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


**Done：** 條文寫在 REQ-004，commit 02d76ceec：FR-004-07～10、AC-004-06～08、OQ-1；REQ-145 FR-145-04、REQ-153 FR-153-26 各補一句。只改規格，沒有動產品碼與 backlog。

**根因：** 不只是解析漏認。CC 是 hook 先執行、再判定權限；ommd 相反，權限放行後才執行 hook，所以 `allow` 沒有機會生效。修正要調整順序，不能只改 `parse_pre_tool_use_deny`。

**CC 2.1.357 與 ommd 對照**（`-p` 242 例、互動 11 例；隔離 HOME、本機 stub、假金鑰。ommd 欄依 PM 探針與讀碼）：

| 項目 | CC | ommd 現況 |
|---|---|---|
| 頂層 `block`／`approve` | 有效，等同 `deny`／`allow`；與 `permissionDecision` 並存時取較嚴格者 | 都忽略 |
| 頂層其他值 | 不合 schema，屬 hook 失敗 | 忽略 |
| `ask` | 每個模式都詢問，bypassPermissions 與有 allow 規則也一樣；`-p` 拒絕 | 忽略，照常執行 |
| `allow` | 略過一般詢問與分類器；不能略過 deny、ask 規則、受保護路徑（bypass 除外）；plan 的非唯讀呼叫無效 | 沒有作用 |
| `updatedInput` | 取代整個物件；規則、路徑、詢問畫面都用改寫後的參數；沒有決策時只改參數 | 忽略，執行原命令 |
| 多個 hook | 全部執行，`deny`＞`ask`＞`allow`；改寫取後完成者 | 依序執行，遇到 `deny` 就停 |
| exit 1 加合法決策 JSON | 決策照樣採用 | 視為失敗並放行，**`deny` 也失效** |
| `DENY`、沒有或錯誤的 `hookEventName`、JSON 前有文字 | 都不採用 | 當作 `deny` 擋下（較嚴格） |

**第 6 點盤點：** ommd 只執行 PreToolUse、Stop、Interrupt。以 D-135 分支的建置（2026-12-23 12:07，hook 程式與 main 相同與否未逐一比對）對 16 個事件實跑，只有 PreToolUse、Stop 執行；其餘 14 個都沒有執行，也沒有警告。Interrupt 依讀碼。

| 事件（CC 可用的決策） | ommd |
|---|---|
| Stop：`decision: "block"`，有無理由；exit 2 | 有效 |
| Stop：`hookSpecificOutput.additionalContext` | **無效**，CC 會繼續對話 |
| Stop：exit 1 加 `decision: "block"` | **無效**，CC 仍擋下 |
| Stop：`block` 加 `continue: false` | **不符**，ommd 繼續對話，CC 直接結束 |
| Stop：JSON 前有文字的 `block` | ommd 擋下，CC 不採用 |
| Interrupt | 沒有決策，不適用 |
| PreToolUse：`additionalContext` | **無效**（讀碼），CC 會送給模型 |
| UserPromptSubmit、PostToolUse、PostToolUseFailure、PostToolBatch、SubagentStop、PreCompact（頂層 `decision`） | 事件沒有執行 |
| PermissionRequest、PermissionDenied、PreModelSwitch、MessageDisplay（`hookSpecificOutput`） | 事件沒有執行 |
| SessionStart（只有 context）；SessionEnd、Notification、InstructionsLoaded（沒有決策） | 事件沒有執行 |
| UserPromptExpansion、PreSkillShellCommand、ConfigChange、TaskCreated、TaskCompleted、TeammateIdle、Elicitation、ElicitationResult、WorktreeCreate、WorktreeRemove 等 | 未實測；讀碼沒有觸發點 |

**需 PM 裁決：**
1. OQ-1：`deny` 的寬鬆解析是否保留。建議保留，只限 `deny`；照 CC 會讓目前擋得住的把關 hook 無聲失效。
2. FR-004-10：多個 `updatedInput` 取設定順序的最後一個（ommd 自訂）。CC 取最後完成者，結果會隨執行時間改變。

**行為變更（須進 changelog）：** hook 會對之後被拒絕的呼叫執行；`ask` 開始擋下或詢問；核准工具再改寫參數後不重跑 hook（照 CC，ommd 現在會讓 hook 看到改寫後的參數）。

**未驗證：** 關鍵路徑刪除加 `allow` 只依文件，沒有實測，以免執行刪除；HTTP hook 沒有重測，沿用 REQ-305 H2、H3、H15；auto 模式在此環境沒有分類器。
