**Task ID:** USAGE-deny-tools
**From:** pm（wD:pW）
**To:** platform（wD:pZ）
**日期：** 2026-12-22

## Background

`/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 的「Manual 模式不再詢問免權限的工具（D-095）」一節寫「命中 deny 一律拒絕」。實測有例外，使用者會誤以為已禁用。

## 要做的事

1. 在該節的已知限制補上下列內容，並讓「命中 deny 一律拒絕」一句指向這段限制：
   - `create_subagent`、`list_subagents`、`get_subagent`、`terminate_subagent` 目前無法用 `permissions.deny` 或 `--disallowed-tools` 禁用。這四個工具只登記與查詢代理，不執行命令；要禁止代理執行工作，請 deny `Agent`。
   - deny `EnterWorktree`、`ExitWorktree` 目前無效。v0.9.0 也有這個問題。需要限制時請使用預設模式（default），這兩個工具會先詢問。
   - deny 與 ask 的工具名稱目前不支援 `*`，例如 `"*"` 不會生效，啟動時會顯示警告。請逐一寫出工具名稱。
2. 只寫影響與替代做法，不建議 acceptEdits 或 bypassPermissions。
3. 對應編號寫 D-095、D-144。

**限制：** 只改這一節，不改其他節與產品碼。改檔用 Edit，commit 只含 usage.md 與本單。

**Acceptance Criteria：** 三項限制都已寫入，Reply 附 commit 與改後的段落，並通知 pm。

## Reply

三項限制已寫入 D-095 一節，「命中 deny 一律拒絕」已指向「已知限制」。改後的段落：

> - `permissions.deny` 與 `permissions.ask` 規則仍優先：命中 deny 一律拒絕，例外見下方「已知限制」；命中 ask 會詢問，沒有人可回答時拒絕。
> - `dontAsk` 模式不變：沒有命中 allow 規則的工具仍會被拒絕。
>
> 已知限制：
>
> - v0.10.0-rc.1 的 `read`、`glob`、`grep` 讀取工作目錄以外的檔案時也不會詢問。需要限制時，請加上 `permissions.deny` 規則。
> - `create_subagent`、`list_subagents`、`get_subagent`、`terminate_subagent` 目前無法用 `permissions.deny` 或 `--disallowed-tools` 禁用。這四個工具只登記與查詢代理，不執行命令；要禁止代理執行工作，請 deny `Agent`。
> - deny `EnterWorktree`、`ExitWorktree` 目前無效，v0.9.0 也有這個問題。需要限制時請使用預設模式（`default`），這兩個工具會先詢問。
> - deny 與 ask 的工具名稱目前不支援 `*`（D-144）。例如 `"*"` 不會生效，啟動時會顯示警告。請逐一寫出工具名稱。
>
> （對應 D-095、D-144）



依據：docs/acceptance/D-095.md 的 qa 實測、backlog D-144 的 PM 實測，以及 v0.10.0-rc.1 的 permission_rules.rs；我沒有另外實測。

單外發現（未寫入 usage.md）：`sendmessage` 也不在 KNOWN_TOOLS，依原始碼同樣無法 deny；它只在 `--tools default` 時登記，沒有實測。D-095 的 Redo 範圍已包含它。

**Commit：** 40f457d14

**Done：** 2026-12-22 23:41
