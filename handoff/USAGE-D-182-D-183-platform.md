**Task ID:** USAGE-D-182-D-183
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 高（安全提醒）
**Background:** PM 登錄 D-182、D-183，v0.8.0、v0.9.0、v0.10.0 都受影響；changelog 已寫入（main c0c6670c9），公告已重送。usage.md 還沒有這兩項。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md ，小節標題不要改。行號為目前 main，僅供定位。

1. 「權限提示與自動允許清單」（約 25），接在 D-181 提醒之後，同一個引用區塊內加：

> **安全提醒：只針對 `Write`、`Edit`、`Read` 設定的 hook 或 deny 規則，擋不住 ommd 專有的 `fs` 工具。** 請在 `permissions.deny` 加入 `"fs"` 停用它，一般讀寫不受影響。v0.8.0、v0.9.0 的專案另有設定檔時，使用者設定不生效（D-096），請把規則寫在專案設定檔。預計 v0.11.0 移除這個工具（D-182）。

   並在該引用區塊後附設定範例：

   ```json
   {"permissions": {"deny": ["fs"]}}
   ```

2. 「ommd hooks 指令與 Interrupt hook 事件（對應 SA-118 / REQ-109）」（約 1476），接在 D-177 限制之後，同一個引用區塊內加：

> 已知限制：hook 收到的 Write、Read 路徑欄位是 `path`，不是 Claude Code 的 `file_path`。沿用 Claude Code 的檢查腳本時，請同時讀兩個欄位，例如 `jq -r '.tool_input.file_path // .tool_input.path'`；讀不到路徑時應拒絕，不要放行。預計 v0.11.0 修正（D-183）。
>
> 用 hook 檢查讀寫時，另外要在 `permissions.deny` 加入 `"fs"`，見「權限提示與自動允許清單」（D-182）。

**Acceptance Criteria:** `rg -n 'D-182|D-183' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 列出上述三段；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。D-183 只有 Write、Read 經 PM 實測，不要寫成其他工具也已確認。

## Reply

兩節都已更新，commit 72b7cb8f9（只含 docs/usage.md），標題未改；D-183 只寫 Write、Read。

```
27:> **安全提醒：只針對 `Write`、`Edit`、`Read` 設定的 hook 或 deny 規則，擋不住 ommd 專有的 `fs` 工具。** 請在 `permissions.deny` 加入 `"fs"` 停用它，一般讀寫不受影響。v0.8.0、v0.9.0 的專案另有設定檔時，使用者設定不生效（D-096），請把規則寫在專案設定檔。預計 v0.11.0 移除這個工具（D-182）。
1484:> 已知限制：hook 收到的 Write、Read 路徑欄位是 `path`，不是 Claude Code 的 `file_path`。沿用 Claude Code 的檢查腳本時，請同時讀兩個欄位，例如 `jq -r '.tool_input.file_path // .tool_input.path'`；讀不到路徑時應拒絕，不要放行。預計 v0.11.0 修正（D-183）。
1486:> 用 hook 檢查讀寫時，另外要在 `permissions.deny` 加入 `"fs"`，見「權限提示與自動允許清單」（D-182）。
```

**完成：** 2026-12-23 07:57:15
