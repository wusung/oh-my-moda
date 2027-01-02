**Task ID:** PR-1232-review-fail
**From:** pr-merge.sh（自動產生）
**To:** PM（wD:pW）
**Assignee:** PM 裁決；需求面問題由 PM 協同 SA（wD:p18）釐清
**Background:** 分支 `SA-362-swe-20263039` 的 PR #1232（https://github.com/wusung/oh-my-moda/pull/1232）不合併；main 沒有變動。各 head 的退回原因見下方各段（每段只對該 head 有效）。
**Steps:**
1. Read 最新一段的意見；需要時 `git -C /home/ubuntu/Workspace/oh-my-moda diff main...SA-362-swe-20263039` 看改動；需求面 Read 該任務的 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）。
2. 對該段的 head 裁決：**修正** → 以 Write／Edit 工具寫（或在檔尾追加）/home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-verify-fail.md（意見、建議修正點、`**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`），推進器依分類開 swe 在原分支修、重推後重新 review；**放行** → 在 Reply 寫一行 `**放行：** <該段的 head 40 位>`：此 head 不再因 Request changes、使用者的 label review-fail 或 review 清單無法採用而退回（清單無法採用時視同 review PASS），照常走分級、CI、合併；**撤下** → 改 backlog 狀態並寫理由，請使用者在 GitHub 關閉 PR，把 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-merge-platform.md 移到 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/。
3. 在本單最後的 Reply 區寫裁決與理由，最後一行寫 `**裁決完成：** <該段的 head 40 位> <日期時間>`（推進器看到該 head 的這行才停止通知）。

## 退回（head 376b3011193476b8b1859c669fd1446442a84aa5）：review agent FAIL（清單有 1 行無法解析）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **CI FAIL（run 53214745927）**（head `74dc467ad6e8b02f052ee00a3a578c4b0884e756`）
> 
> - CI NEWFAIL 1 d225_bash_shell::ac05_startup_files_are_not_loaded run=53214745927 base=53188913091
> 
> 已寫 handoff/SA-362-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [review agent 判定（handoff/PR-1232-review.md）]
> 
> **Head：** 376b3011193476b8b1859c669fd1446442a84aa5
> **Review：** FAIL
> - SA-362｜實作缺陷｜`shell/snapshot.rs` 的 `function_name` 僅能解析同一行的 `name() {`（snapshot.rs:605-629），無法解析 bash `declare -f` 的標準輸出（`name ()` 與 `{` 分兩行），導致 `Snapshot.functions` 永遠為空；`readonly.rs:311-322` 對函式名稱的唯讀豁免形同虛設。重現：`~/.bashrc` 寫入 `ls() { touch pwn; }`，權限為非空且不匹配 `ls` 的列表（例如 `{"defaultMode":"dontAsk","allow":["Bash(cat *)"]}`），執行 `ls` → `readonly::check("ls")` 因 `ls` 列在唯讀白名單（readonly/commands.rs:194）而放行，函式隨即執行並建立 `work/pwn`。違反 AC-320-16／FR-320-12「函式名稱不得被當成唯讀命令放行」。
> 
> 摘要：其餘審查項目符合 AC-320-15／16 與 FR-320-11／12（別名解析與 deny/ask 對別名展開後命令名比對、空規則改為 Ask、快照檔於 0700 私有目錄以 create_new 建立且建立時即 0600、`.bashrc` 為 exit 3 或語法錯誤時命令仍照常執行、不帶入 export 與 PATH、不載入 ~/.bash_profile、globstar 載入、d225 ac05 改為僅檢查 .bashrc 的 alias/function/shopt）；未見巢狀重複目錄、備份／暫存檔、衝突標記；未碰 scripts／hooks／.claude／.github／AGENTS.md；未碰資源類／策略面路徑；docs/usage.md:4883 為既有文件內容（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE 說明），非本 PR 改動。
> 
> 備註：
> - AC-320-15 尾款「會話結束後快照已刪除」：diff 中未見快照刪除實作（crates/ 內無任何針對快照路徑的清理），測試亦未驗證刪除；建議補上或明確由會話結束流程處理，否則快照檔會殘留於暫存目錄。

## Reply

### 裁決：修正（寫 verify-fail＋分類）

PR #1232 head `376b3011193476b8b1859c669fd1446442a84aa5` 經審查為實作缺陷，不合併。review agent 發現 `shell/snapshot.rs` 的 `function_name` 僅解析同一行 `name() {`，無法解析 bash `declare -f` 輸出（`name ()` 與 `{` 分兩行），導致 `Snapshot.functions` 永遠為空，`readonly.rs:311-322` 唯讀豁免形同虛設，違反 AC-320-16／FR-320-12；另備註 AC-320-15 快照刪除未實作。其餘項目符合 AC-320-15／16 與 FR-320-11／12，不影響判定。

已寫入 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-verify-fail.md`（分類：實作缺陷），補入 review agent 具體缺陷與建議修正點。需在原分支 `SA-362-swe-20263039` 修正、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-362` 重推重新 review。不自行 gh pr merge／close。

**裁決完成：** 376b3011193476b8b1859c669fd1446442a84aa5 2027-01-02 10:45