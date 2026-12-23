**Task ID:** SA-346、D-202（規格：其他 hook 事件與 hook 輸出差異）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** D-202 先做（Medium，範圍小），SA-346 接著做（High，可延後到 v0.12.0）。
**Background:** 依你在 /home/ubuntu/Workspace/oh-my-moda/handoff/D-196-spec-sa.md Reply 的盤點。D-196 條文已採用：OQ-1 保留 `deny` 的寬鬆解析並加警告；多個 `updatedInput` 取設定順序的最後一個。不支援的事件沒有警告，另立 D-201，不需條文。

**Scope：**
1. **D-202，補進 REQ-004：** `Stop` 的 `additionalContext`、exit 1 加合法 `block`、`block` 加 `continue: false`；`PreToolUse` 的 `additionalContext`。`Stop` 在 JSON 前有文字時，ommd 擋下而 CC 不採用：請提出保留或照 CC 的建議與理由。
2. **SA-346，新 REQ：** 第一批事件為 `UserPromptSubmit`、`PostToolUse`、`PostToolUseFailure`、`SessionStart`、`SessionEnd`、`PermissionRequest`、`SubagentStop`、`PreCompact`。每個事件寫明觸發時機、matcher 對象、輸入欄位、可用決策與輸出的去處、逾時、互動與 `-p` 的差異，並各附可測的 AC。其他事件只列清單與優先序建議。
   - 已知：CC 在訊息排入佇列時就觸發 `UserPromptSubmit`，每則一次（PM 實測，REQ-308 Q11）。
   - 依實作相依性提出分批建議，每批能獨立合入。
   - 說明與 managed 限制（REQ-167）、資料夾信任（REQ-293）、safe mode（REQ-051）、`onFailure`（REQ-145）的關係。

**Constraints:** 安全方向的行為不得比 CC 寬。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；指令用 Bash tool 實際執行並貼真實輸出；改 repo 檔用 Edit／Write；隔離 HOME、本機 stub、假金鑰；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
**Done when:** D-202 與 SA-346 的條文分別 commit，Reply 附實測對照與 commit，各自完成時通知 pm。

## Reply

**Done：** 兩份條文已分別提交，均為 CC 2.1.357 實測（隔離 HOME、本機 stub、假金鑰，2026-12-23）。

| 任務 | 條文 | commit |
|---|---|---|
| D-202 | REQ-004 FR-004-11～14、AC-004-09～11 | e61277145（pm 採用：c6ca83754） |
| D-202 OQ-3 補充 | REQ-004 FR-004-15、AC-004-12 | 7c2a71413 |
| SA-346 | REQ-309（新）、README 索引 | 7be750365 |

**D-202 實測對照（完整表在 REQ-004）：**
| Stop 輸出 | CC | ommd（D-135 分支建置） |
|---|---|---|
| `additionalContext` | 2 次請求 | 1 次請求 |
| `block`＋exit 1 | 2 次 | 1 次 |
| `block`＋`continue: false` | 1 次 | 2 次 |
| `block` 前後有文字 | 1 次 | 2 次 |
| 每次都 `block` | 9 次請求後強制結束 | 3 次請求後強制結束 |
- 另外查出並納入：Stop 輸入缺 `stop_hook_active`、`last_assistant_message`；繼續時下一次請求遺漏模型剛才的回答。
- `-p` stdout（回答依序為 ANS1、ANS2）：`additionalContext` → `ANS1ANS2`；`block`、exit 2 → `ANS2`；`continue: false`＋`block` → 空。

**SA-346 待裁決：**
- OQ-1：`updatedToolOutput` 結構不符時，CC 不提示就交出原始結果。建議照 CC，另加警告。
- OQ-2：多個 `PermissionRequest` hook 衝突時，CC 由先完成者決定，結果不固定。建議 `deny` 優先。
- 條文中其他標「ommd 自訂」的項目也需核准：matcher 相容警告、結果依設定順序合併、`block` 未採用時的警告、SIGTERM／SIGHUP 時執行 `SessionEnd`、`PreCompact` 不把 JSON 加入摘要指示。

**需要 pm 留意：**
1. matcher 改照 CC 會影響現有的 `PreToolUse`：`Edit` 不再符合 `NotebookEdit`，只寫部分名稱的把關 hook 會不再觸發。已要求啟動時警告並寫入 changelog。
2. ommd 多處提示執行 `/compact`，但指令清單（`slash_commands/registry.rs`）沒有登記，讀碼也找不到處理程式；未實際執行確認。自動壓縮只以一行說明取代舊訊息，沒有產生摘要。`PreCompact` 因此只能先支援擋下，建議另立缺陷。

**未證實：** `PermissionRequest` 在 `auto`、`plan` 模式的行為（stub 環境無法使用分類器）；它能否核准關鍵路徑刪除（不執行刪除，條文規定不得核准）；自動觸發的 `PreCompact` 依文件。

**PM 裁決（2026-12-23）：** 採用 REQ-309。OQ-1 照 CC 交出原始結果並每次警告；OQ-2 `deny` 優先；其他「ommd 自訂」項目全部核准。matcher 改照 CC：完整名稱正確但不再涵蓋相似名稱時不警告，改由 changelog 與 usage.md 說明。`/compact`：提示文字登錄 D-204，指令與模型摘要登錄 SA-347，規格單為 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-spec-sa.md 。
