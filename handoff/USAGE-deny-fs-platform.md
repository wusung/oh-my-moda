**Task ID:** USAGE-deny-fs（docs/usage.md 補充，對應 D-148、D-149）
**From:** pm（wD:pW）
**To:** platform
**日期：** 2026-12-23
**優先序：** 中（安全說明；不擋部署與合併）

## Background

`docs/usage.md` 的 D-084、D-095 兩節建議用 `permissions.deny` 限制工具或讀取。PM 實測（v0.8.0-rc.17、v0.9.0-rc.6、v0.10.0-rc.2）這樣不夠：ommd 專有的 `fs` 工具不受 `Read`、`Edit`、`Write` 規則限制，`Grep` 不受 `Read` 規則限制，指定路徑的規則也可能不生效。依據：/home/ubuntu/Workspace/oh-my-moda/handoff/D-148-path-rules-sa.md 。

## 請做

只改 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`：

1. D-084 的已知限制：補「禁止寫入時，除了 `Edit`、`Write`，還要 deny `fs` 與 `Bash`」。
2. D-095 的已知限制，建議以 deny 限制讀取之處：補「還要 deny `fs`、`Grep`；Bash 命令也能讀檔。指定路徑的規則目前不可靠，機密檔請移出 ommd 讀得到的位置（D-148）」。
3. 說明核准詢問的一節（沒有就放在權限模式一節）：補「回合進行中不要先輸入 `y` 或 `yes`。之後出現的核准詢問會把它當成答案，直接執行（D-149）」。
4. 只寫影響與建議，不寫繞過方式。

## Acceptance Criteria

- 三處都已補上，並標出 D-148 或 D-149。
- 用 Edit 修改，用 Bash 實際 commit，把 hash 與 `git show --stat` 的真實輸出貼在 Reply，再通知 pm。

## Reply

三處都已補上：D-084 已知限制（D-148）、D-095 已知限制（D-148）、「權限提示與自動允許清單」節首（D-149）。內容依 PM 的實測結果撰寫，我沒有另外實測。

**Commit：** 891ae9708

`git show --stat`：

    commit 891ae97084ad5c27d3a6b296ec57dab54688ffde
    Date:   Wed Dec 23 00:09:06 2026 +0800
    
        USAGE-deny-fs: usage.md 補 deny 規則與核准詢問的安全說明（D-148、D-149）
        
        Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
    
     docs/usage.md | 5 ++++-
     1 file changed, 4 insertions(+), 1 deletion(-)

**Done：** 2026-12-23 00:09
