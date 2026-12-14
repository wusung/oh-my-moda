**Task ID:** PR-117-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-217 的 PR #117（swe 分支 `SA-217-swe-20261315`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 13b063ff8564651b1254ceadc0c140281e64b76a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-117/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-217 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-217-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-117/PR.diff | 156／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-117/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-117/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `13b063ff8564651b1254ceadc0c140281e64b76a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-117-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 13b063ff8564651b1254ceadc0c140281e64b76a
**Review：** FAIL
- SA-217｜實作缺陷｜commands/agent_prompt.rs 兩處編譯錯誤導致 `cargo test --workspace` 不綠（違反 AC-217-05）：（1）`resolve_agent` 簽名使用 `AgentType`，但該檔僅 `use crate::*`；cli src 全域僅 filter.rs 匯入 `oh_my_moda_agent::subagent::AgentType`，crate root（main.rs）未匯入亦未重出 → E0433；（2）`filter_by_label(agent_types.to_vec(), target).into_iter().collect::<Vec<&AgentType>>()`：filter_by_label 回傳 `Vec<AgentType>`（owned），owned item 無法 collect 進 `Vec<&AgentType>`（無對應 FromIterator 實作）→ E0277。13b063ff 僅修了 tests.rs 的 `crate::filter` 匯入路徑，未修上述兩處；CI head d9b8176d 已 build 失敗（run 49168138795）。AC-217-01/02/03/04 設計符合（精確名稱優先、大小寫不分名稱、二義標籤拒絕、不存在代理回錯誤並 exit 1、透過 throwaway forward_subagent 執行不寫入主會話歷史），但 AC-217-05 無法通過，退回 SA-217-swe-20261315 修正後重推。
