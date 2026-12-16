**Task ID:** PR-246-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-090 的 PR #246（swe 分支 `SA-090-swe-20261553`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bf8dfb08627d5466ec6182b9a94b18fde459279c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-246/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-090 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-246/PR.diff | 85／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-246/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-246/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bf8dfb08627d5466ec6182b9a94b18fde459279c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-246-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** bf8dfb08627d5466ec6182b9a94b18fde459279c
**Review：** PASS

審查摘要：PR #246（SA-090-swe-20261553，head bf8dfb08627d5466ec6182b9a94b18fde459279c）僅修 SA-090 驗收失敗的四個客戶端可控實作缺陷，與 docs/acceptance/SA-090.md #1~#4 逐條對應：(1) 無訂閱時 `setup-token` 明確報錯、exit 1、不產生檔案（現 tree 已符合，未動）；(2) 儲存路徑由 `~/.ommd/.setup-token.json` 改為驗收腳本檢查的 `~/.ommd/token.json`，建檔後 `set_permissions(0o600)`，符合 AC-079-02；(3) `setup.rs` `build_model` 在未設定其他 API Key 時以 setup-token 檔作為 api_key 後援，供 `--print` 非互動認證（客戶端半；伺服器端是否接受該 token 為 QA 沙盒行為，不在客戶端可控），符合 AC-079-03；(4) `auth logout` 併同移除 setup-token 檔（本地撤銷半；伺服器端 401 不在客戶端可控），符合 AC-079-04。

自動檢查無例外（無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 變動、無資源類／策略面路徑、無憑證）。REQ-079 在 REQ-221-auth-methods.md 已列為作廢、SA-090 關閉（不做），本 PR 不改該裁決，僅修客戶端可控的驗收實作。驗證：`cargo check --workspace --tests` 通過；`commands::setup_token` 新增 3 測試全通過，其餘全綠，唯兩個先前既有抖動失敗（`commands::import::build_plan_codex_extracts_model_from_toml`、`d018_input_echo::d018_echo_restored_after_session_exit`，單獨重跑 pass）與本任務無關；docs/test-reports/SA-090.md、docs/qa/SA-090.md 為平台預期產物，不列為問題。判定 PASS，可由 platform 以腳本用 merge commit 合併入 main。
