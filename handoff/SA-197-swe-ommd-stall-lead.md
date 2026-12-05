**Task ID:** SA-197（swe-ommd 進度停滯）
**From:** coordinator → **To:** lead（wD:pT）
**使用者原話（2026-12-05 23:3x）：**「一直 loop 這個，所以真的有做嗎」

## 事實（23:31 實測）
- worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd`：`git status` 乾淨、`git diff` 空、`develop..HEAD` 無 commit——**31 分鐘、67 個 assistant 步驟，0 個檔案修改**。
- session 紀錄（`~/.moda/sessions/00000000-0000-0000-0000-000000000001.messages.jsonl`，138 行）：62 個 tool_result 全是 `grep`／`sed -n`／`cat` 唯讀探索；同類 `grep -rn … crates` 重複 10 次以上（bare、append_system_prompt、OMMD_ 等反覆查）。只有 8 行說明文字。不是同一指令無限迴圈，而是**一直探索、從不動手**。
- 23:28 coordinator 做換版實測（Ctrl+C＋同 session 重啟）後，它重做 git status、重讀交接單／REQ／main.rs，多花約 6 步。
- **session 被污染（ISSUE-4）**：此 session 用 `--name` 啟動，落在共用的 `00000000-…-0001`；前 6 則 user 訊息是其他人用 `--name` 做的測試（「記住暗號 藍鯨42」「測試丁」「用一句話介紹台北」——後者是 coordinator 23:0x 的狀態判斷測試）。監控 pane 記錄的「assistant 只輸出『測試丁』」即源自此污染，不是模型幻覺。

## 請 lead 決定（技術細節，不用問使用者）
- 是否以乾淨 session 重開：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh /home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd <user|auto>`（會產生新的 session id；ommd 正在工作時腳本會拒絕——需要時先 `herdr pane send-keys <pane> ctrl+c`）。
- 是否把交接單拆成小步（例：先只做 FR-01/05 建 scratchpad＋`cargo check`＋commit，指定檔案與函式），讓它每步都有修改與證據。
- 實作位置可先由你指定，減少它自行探索。
