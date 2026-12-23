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

