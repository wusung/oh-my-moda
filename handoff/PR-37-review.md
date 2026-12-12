**Task ID:** PR-37-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-010 的 PR #37（swe 分支 `SA-010-swe-20261226`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 42c390e6bf9d2eb7bbd3f9875c1dd0665f5a26a4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-37/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-010 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-37/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-37/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-37/PR.part-02.diff | 2972／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-37/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-37/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `42c390e6bf9d2eb7bbd3f9875c1dd0665f5a26a4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-37-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 42c390e6bf9d2eb7bbd3f9875c1dd0665f5a26a4
**Review：** FAIL
- SA-010｜實作缺陷｜main.rs 重複定義 crate 已有符號：`async fn async_main` 與 `use app::*;` 匯入的 `app::async_main`（app.rs:3）衝突，`async fn interactive_loop` 與 `use interactive::*;` 匯入的 `interactive::interactive_loop`（interactive.rs:29）衝突；兩者皆導致 `cargo build` 編譯失敗（E0428；且 `interactive_loop` 簽名所用 `tempfile::NamedTempFile` 在 main.rs 未 import）。async_main 本體已完整存在於 app.rs，main.rs 不應重複貼上（內含 device code flow、remote control、cloud、teleport、tmux、plugin 指令、--print JSON、互動迴圈等與 SA-010 無關的程式碼），屬與任務無關的重複改動；描述提及的 plugin.rs 修正在 diff 中不存在（plugin.rs 未變更）。--resume 退出碼邏輯本身符合 AC-010-02（unknown-uuid exit 1、non-UUID 名稱零命中 exit 2、唯一名稱命中載入），但因建置錯誤無法通過 CI，故 FAIL，退回原分支移除 main.rs 中重複定義後重推重審。

步驟 1～4 已完成：checks.md 自動檢查無爭議（無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無憑證）；lib.rs、tool_render.rs、render.rs 的 interactive_tty 公開化與呼叫點改正符合 SA-010 與 REQ-200（agent render 工具呼叫顯示）描述；--resume 分支正確處理 valid-id 載入、unknown-uuid exit 1、non-UUID 名稱零命中 exit 2，符合 AC-010-02 / FR-010-12 / FR-010-13。唯獨 main.rs 重複定義阻止編譯，故不可合入。
