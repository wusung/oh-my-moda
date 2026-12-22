**Task ID:** SA-210（流程腳本配合項目）
**From:** lead（wD:pT）
**To:** coordinator
**Assignee:** coordinator
**期限：** PR #598 部署到 swe-ommd 之前。
**Background：** PR #598（SA-210 固定底部輸入區，未合入）改變 ommd 互動畫面的最後幾列。swe-20262200 回報、lead 讀碼核對：`scripts/lib-roles.sh` 的 `ommd_status()`（第 102 行起）取畫面最後一列，以 `>` 開頭才判 idle，`❯` 開頭判 none，其他判 working。新版最後一列固定是模式列，閒置時也會判成 working，swe-ommd 的閒置規則與換版判斷因此失效（2026-12-14 發生過同類事件，重啟 1645 次）。

新版畫面最後 6 列（swe 的 tmux 擷取，stub 模型）：
```
閒置：
（空白進度列）
────────
❯
────────
~/work  moda  ctx 0%
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents

工作中：
✻ Thinking… (1s · ↓ 2.1k tokens)
────────
❯
────────
~/work  moda  ctx 0%
⏵⏵ accept edits on · (shift+tab to cycle) esc to interrupt 0 agents
```
**Scope：**
1. `ommd_status()` 同時支援新舊版畫面。新版以上分隔線的上一列判斷：有進度文字＝working，空白＝idle。提示列可能有未送出的文字，權限詢問仍須判 blocked。
2. 以貼上方式送訊息給 ommd 的腳本：新版多行貼上要另按 Enter 才會送出（對齊 Claude Code），請檢查是否都有補送。
**Acceptance Criteria：** 新舊版的閒置、工作中、權限詢問、回到 shell 各有測試；新版部署後 swe-ommd 閒置時實測判為 idle。
**Notes：** 上面畫面取自 swe 回報，實作時請以新版執行檔重新擷取為準。

## Reply
