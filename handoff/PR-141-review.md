**Task ID:** PR-141-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-221 的 PR #141（swe 分支 `SA-221-swe-20261352`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e0144f41036a45b4ccd0775e92877f5a73dc66bf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-141/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-221 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-141/PR.diff | 732／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-141/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-141/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e0144f41036a45b4ccd0775e92877f5a73dc66bf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-141-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e0144f41036a45b4ccd0775e92877f5a73dc66bf
**Review：** FAIL
- SA-221｜實作缺陷｜commands/auth 端的 AuthCommands 型別不統一：crates/oh-my-moda-cli/src/commands/auth/args.rs 既 `use crate::commands::auth::AuthCommands` 再自行定義 `pub(crate) enum AuthCommands`（同名異型），`Commands::Auth` 綁的是 args.rs 端的型別；而 crates/oh-my-moda-cli/src/commands/auth/mod.rs 另定義 `AuthCommands` 並以 `pub(crate) async fn run(cmd: AuthCommands)` 接收，app.rs 把 args.rs 端的值傳入 `commands::auth::run(auth_cmd)`，型別不相容，無法通過 `cargo check` 編譯。與 PR 聲稱的本機驗收（cargo check --workspace --tests 通過）及 FR-221-02 命令入口需求矛盾，須統一為同一 AuthCommands、重新編譯通過後再重推。

兩項修正本身符合驗收條件：credential.rs AuthSource::None 回傳 CredentialMethod::None（as_str "none"），滿足 FR-221-06 未登入 method 輸出 "none"、與 loggedIn:false／source:"none" 一致；login.rs resolve_provider 在 TTY 且未給 --provider 時列出可選 provider（moda 排第一，Enter 預設），非 TTY 維持以 moda 預設，滿足 FR-221-02。未動到 scripts／hooks／.claude／.github／AGENTS.md；無備份／暫存檔、無巢狀重複目錄、無衝突標記；所有 .rs 均在 crates/ 下，diff 內不含憑證值。建議平台／qa 補確認三項非阻礙觀察：(1) docs/notes/swe/SA-221.md 與 oh-my-moda/docs/notes/swe/SA-221.md 並存兩份 swe 筆記，內容與時間戳不同；(2) status.rs 輸出 expires_at，REQ-221 FR-221-06 寫的是 expiresAt（M0-M2 欄位皆為 null 並被 skip_serializing_if，第一階段不影響，第二階段需統一）；(3) app.rs 中 tracing_subscriber 的呼叫僅有換行格式化，與本任務行為無關。
