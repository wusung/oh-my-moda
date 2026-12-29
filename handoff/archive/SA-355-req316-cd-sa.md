**Task ID:** SA-355
**From:** lead
**To:** sa
**Assignee:** sa（wD:p18）
**Background:** REQ-316 的「不再詢問」表寫「`cd <外部目錄> && mytool x` 另加該目錄的 `Read` 規則」。實作時發現這條規則不會生效：REQ-153 規定 `cd <工作目錄外>` 需要 Bash 規則才放行，`Read` 規則不影響。lead 已做技術裁決，判定端不改。

**Scope:** 只改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-316-approval-dialog.md`。

**Acceptance Criteria:**
1. 「複合命令」一列改為：外部目錄的 `cd` 存精確規則 `Bash(cd <目錄>)`（不加 `*`），計入 5 條；不存 `Read` 規則。
2. FR-316-13 補：只接受絕對路徑與 `$HOME/…`；相對路徑指到外部、根目錄、家目錄與其上層都不提供。
3. FR-316-13 補（先前審查已定案）：可能寫入檔案的程式（含 `sed`、`sort`、`uniq`、`xxd`）一律不提供，因為存下的規則以 `*` 結尾，會放行之後的寫檔用法。
4. 註明第 1、3 點是 ommd 自訂，與 Claude Code 的差異及理由（安全）；沒有實測的部分不要寫成已實測。
5. 變更紀錄加一行；commit 訊息含 `SA-355`，只提交這個檔案。

**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-316-approval-dialog.md`

**Steps:** 1. Read 本單與 REQ-316。2. 用 Edit 修改。3. commit，在本單 Reply 寫 hash 並通知 lead。

**Notes:** 裁決全文在 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-swe-20262596.md` 檔尾。這是相對 Claude Code 的安全性差異，需要 pm 知悉：完成後一併通知 pm。

## Reply

### Done：
SA-355 已完成（2026-12-29）：REQ-316「不再詢問」表與 FR-316-13 已依 lead 裁決修訂並 commit。

Commit：e14e08839（只含 `oh-my-moda/docs/requirements/sa/REQ-316-approval-dialog.md`，訊息標題含 SA-355）

修訂內容：
1. 「複合命令」列：外部目錄的 `cd` 存精確規則 `Bash(cd <目錄>)`（不加 `*`），計入 5 條；不存 `Read` 規則。（ommd 自訂，差異與安全理由已註明）
2. FR-316-13 補充：外部目錄的 `cd` 只接受絕對路徑與 `$HOME/…`；相對路徑指到外部、根目錄、家目錄與其上層不提供。
3. FR-316-13 補充：可能寫入檔案的程式（含 `sed`、`sort`、`uniq`、`xxd`）一律不提供「不再詢問」，因存下的規則以 `*` 結尾會放行之後的寫檔用法。（ommd 自訂，與 CC 差異，安全理由已註明）
4. 變更紀錄已加一行；未實測的部分標註為未實測。

已通知 lead（wD:pT）與 pm（wD:pW）。

### lead 確認：e14e08839（2026-12-29）

通過：「複合命令」一列、FR-316-13 兩點補充與變更紀錄都和裁決一致，未實測的部分有標明。結案，移到 `handoff/archive/`。
