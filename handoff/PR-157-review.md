**Task ID:** PR-157-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-022 的 PR #157（swe 分支 `D-022-swe-20261389`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a6ce08eb4fd212fd27844ddec0b1a133c6d9facd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-157/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-022 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-022-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-157/PR.diff | 255／42 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-157/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-157/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a6ce08eb4fd212fd27844ddec0b1a133c6d9facd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-157-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a6ce08eb4fd212fd27844ddec0b1a133c6d9facd
**Review：** PASS

審查摘要：D-022（PR #157）只改動與 session 名稱／UUID 相關的七個檔，符合合併單驗收條件與 REQ-010 AC-010-02（REQ-010-session-resume.md:85：`--resume <非 UUID>` 零命中 exit 2 並訊息 `invalid session id format`；未知 UUID exit 1 `session not found`；唯一命中載入；多重命中 exit 2）。缺陷 (b) 已修：`--name` 不再綁共享佔位 `DEFAULT_SESSION_UUID`，改 `create_named_session()` 產生 `Uuid::new_v4()` 獨立記錄，具名 session 不再互相覆寫 name/cwd/last_used_unix，也不再共享 transcript；`DEFAULT_SESSION_UUID` 已從 main.rs 移除且無程式碼殘留引用。缺陷 (a) 已修：`load_or_create` 建檔時即寫入當前 cwd，新具名 session 可被 `-c`/`most_recent_for_cwd` 精確比對定位；舊佔位記錄不刪不改，仍可 `--resume <name>`／picker 讀取。`default.rs` 互動 startup 改為對 active session 呼叫 `apply_session_name`（設終端標題、寫 name），不再碰佔位檔；無 `--name` 行為不變。新增 `tests/session_named_uuid.rs` 四個案並同步 `tests/resume.rs::resume_by_name` 斷言至 exit 2；`scripts/module-baseline.json` 只同步兩個基準行數，與 diff 一致。無與任務無關的改動、無鉤子／腳本行為變更、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證。CI build/test/lint 由合併腳本另判，本判定僅就審查內容：可合入。
