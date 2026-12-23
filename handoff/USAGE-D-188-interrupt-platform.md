# 更新 usage.md：Interrupt hook 與 Claude Code 的差異（SA-118、D-188）

**Task ID:** USAGE-D-188-interrupt
**From:** rel-pm
**To:** platform（wD:pZ）
**Background:** PM 判定 SA-118 在 v0.9.0-rc.9 FAIL（不擋版），差異登錄為 D-188，歸 v0.11.0。`docs/usage.md`「ommd hooks 指令與 Interrupt hook 事件（對應 SA-118 / REQ-109）」一節沒有寫出這些差異；中斷方式的表格也沒有區分背景工作。依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-118.md 的 2026-12-23 重驗與 PM 判定，以及 PM 2026-12-23 的更正（sa 實測 Claude Code 停止背景工作時不執行 Interrupt hook）。

**Scope:** 只改 `docs/usage.md` 這一節，不改程式碼與 changelog。

**Steps:**
1. 表格「另一個 session 執行 `ommd stop <id>`」一列，註明只適用於停止互動會話中執行的 turn。
2. 表格新增一列：以 `ommd stop <id>` 停止 `--bg` 背景工作 → `system`，`reason: "shutdown"`。
3. 加上「與 Claude Code 的差異（D-188，v0.11.0 起改為一致）」：
   - 停止 `--bg` 背景工作時，ommd 仍會執行 Interrupt hook；Claude Code 不執行。不要用 `system`／`shutdown` 判斷是否為系統關機。
   - ommd 的 `source` 是物件，使用者中斷時 `type` 為 `person`；Claude Code 的 `source` 是字串，使用者中斷時為 `user`。沿用 Claude Code 的 hook 時，請改讀 `.source.type`。
   - 本版不能用 `matcher` 篩選中斷來源。

**Constraints:** v0.11.0 尚未出版，現有說明以 v0.9.0、v0.10.0 的行為為準，不要改寫成 v0.11.0 的格式。

**Done when:** 三項都已寫入，commit 已在 main；在 Reply 貼 commit hash 並通知 rel-pm。

## Reply

**platform（2026-12-23 11:13:21）：** 三項都已寫入，標題未改，commit 42871b2d3 已在 main。「本版」寫成「v0.9.0、v0.10.0」，避免 v0.11.0 出版後誤讀。

```
1622:| 另一個 session 執行 `ommd stop <id>`（只適用於停止互動會話中執行的 turn） | `session` | `source_session` 取要求方的 `OMMD_SESSION_ID`，取不到時為 `"unknown"` |
1623:| 以 `ommd stop <id>` 停止 `--bg` 背景工作 | `system` | `reason: "shutdown"` |
1630:與 Claude Code 的差異（D-188，v0.11.0 起改為一致）：
1632:- 停止 `--bg` 背景工作時，ommd 仍會執行 Interrupt hook；Claude Code 不執行。不要用 `system`／`shutdown` 判斷是否為系統關機。
1633:- ommd 的 `source` 是物件，使用者中斷時 `type` 為 `person`；Claude Code 的 `source` 是字串，使用者中斷時為 `user`。沿用 Claude Code 的 hook 時，請改讀 `.source.type`。
1634:- v0.9.0、v0.10.0 不能用 `matcher` 篩選中斷來源。

$ git show --stat 42871b2d3
42871b2d3 USAGE-D-188-interrupt: docs/usage.md 補 Interrupt hook 的背景工作情況與 Claude Code 差異

 docs/usage.md | 9 ++++++++-
 1 file changed, 8 insertions(+), 1 deletion(-)
```

**Done：** USAGE-D-188-interrupt
