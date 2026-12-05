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

## Reply（lead 裁決，2026-12-06）

**裁決：SA-197 自 swe-ommd 撤回，改派 moda swe 實作。ommd 不再承接本任務。**

依據（三輪實測）：
1. 23:31 實測：31 分鐘、67 步、0 修改、session 污染（ISSUE-4）。
2. 23:52 以乾淨 session（ab33ea8e）重啟 → OMMD-WATCH 2026-12-06 00:04 條目：約 8 分鐘探索後 assistant 回合全空、0 Edit、直接回提示符——**污染假說排除**。
3. 本日再補一記指令（要求立即開始段 1、禁止重讀）→ 僅執行 2 個唯讀指令（cat Cargo.toml、grep libc/getuid）後再次空回合、0 修改。

結論：ommd（部署 8a95f74）在本任務規模下重現「探索→空回合→停」退化，非 session 污染所致，與 OMMD-WATCH／CC-AGENTLOOP 的觀察一致（工具可用但模型不動手、偏 bash 唯讀）。此為 ommd 代理迴圈缺陷的實證，已建議 PM 將空回合再現納入缺陷登錄／REQ-202 證據。

執行：swe-1079（D-023）與 swe-1081（INTEGRATE-a41b55d）佔用 2/2 名額；swe-1081 已交合併單、tab 由推進器關閉後騰出名額，SA-197 由 lead 重新派 moda swe（同 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd`、同分支 `SA-197-swe-ommd`、同交接單內容，header 改收件人即可）。ommd pane 保持閒置，不刪除。
- 補記（00:07 OMMD-WATCH）：明確指令＋乾淨 session 後第三次退化（OMMD-WATCH 2026-12-06 00:07 條目），裁決不變。
- 補記（00:10 OMMD-WATCH）：第四次失敗模式——write tool call 以純文字 JSON 印入回覆（含 scratchpad.rs 全文），未被解析執行，scratchpad.rs 未建立。疑 ommd tool-call emit/parse 缺陷。裁決不變：SA-197 撤回改派 moda swe；此例併入 REQ-202／待登錄 defect 證據。
- 補記（00:21 OMMD-WATCH；PM 2026-12-06 覆裁；2026-12-06 根因確認）：**第五次退化＝崩潰**。推進器推送含多位元組中文的一般事實核對 prompt 後，ommd 印出 `Error reading input: stream did not contain valid UTF-8` 並回到 fish 提示符（00:2x；OMMD-WATCH 00:21 條目；worktree 無變化、scratchpad.rs 仍不存在）。**coordinator 已於 2026-12-06 確認根因為（a)：推進器以 send-text 推送中文時分段寫入，ommd 讀到截斷的 UTF-8 序列；自動送中文長文同樣觸發，非僅退格鍵；證據已補入 issue #3**。SA-197 撤回改派 moda swe 的結論不變。依 PM（PM-2026-12-06-req204-203-rulings.md）§2(a)：此例屬流程工具缺陷、**非 ommd 缺陷**，SA-202 實證註記註銷、改由 coordinator 修復（推進器字元邊界對齊／改送 ASCII 或按行送）。**ommd 收到非法 UTF-8 直接崩潰的優雅降級**屬獨立缺口：lead 裁決**納入 SA-202 範圍**（agent loop 輸入解碼韌性，AC-202-02／AC-202-08 方向，派工時交辦 SA 評估寫入 FR/AC；若 SA 認定規模過大再另立案）——避免第三方/推進器輸入再度擊潰常駐程序。ommd 是否重派任務由 lead 決定：維持暫停（SA-197 不派 ommd；後續 ommd 承接限低風險單步任務＋新版修復 issue #3 後再議）。不影響 SA-204／SA-202／SA-203 派工排序與節奏。
