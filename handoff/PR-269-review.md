**Task ID:** PR-269-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-221 的 PR #269（swe 分支 `SA-221-swe-20261593`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b856bca4259ea93698ba2b5a00ee067ff372d29b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-269/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-221 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-269/PR.diff | 716／138 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-269/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-269/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b856bca4259ea93698ba2b5a00ee067ff372d29b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-269-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b856bca4259ea93698ba2b5a00ee067ff372d29b
**Review：** PASS

審查範圍：僅本批單一任務 SA-221（PR #269，分支 SA-221-swe-20261593，REQ-221 第一階段 M0-M2：moda API key 登入、憑證庫、`ommd auth login/logout/status`、認證來源優先順序）。

核對結果：
- 11 個改動檔案、+716／-138，全部在 `crates/` 內；checks.md 各項皆無：無 `crates/` 外的 .rs、無巢狀重複目錄、無備份/暫存檔、無衝突標記、未碰 scripts/hooks/.claude/.github/AGENTS.md、無資源/策略路徑（故 PASS 後可由 platform 腳本以 merge commit 合併）、無憑證。
- 與 REQ-221 及合併單驗收條件：`--method oauth|device` 印「第一階段僅支援 api-key」並 exit 1；TTY 下不回顯提示讀取 API 金鑰並設 5 分鐘逾時，非 TTY 讀 stdin 一行；不提供以命令列參數傳入金鑰；再次登入同一 provider 覆寫既有憑證；憑證寫入 `~/.ommd/.credentials.json`（檔 0600、目錄 0700、temp file + rename）；`logout [--provider]` 冪等、無憑證時印「已是登出狀態」且 exit 0、僅全量登出時移除長效 setup-token；`status [--json|--text]` 輸出 `loggedIn`/`activeProvider`/`method`（api-key｜oauth｜device｜none、`CredentialView` 連字序列化）/`source`（config:／credential-store／env:／none，不洩漏值）/`credentials` 陣列，唯讀本機、不發網路請求；`resolve_auth_source` 依 FR-221-08 順序（設定檔 model.api_key > 憑證庫 OAuth/device > 憑證庫 api-key > OMMD_* 環境變數 > none）。
- 測試：新增 `agent/auth/tests.rs`（8 筆，ENV_GUARD 序列化）、`cli login/tests.rs`（`parse_provider_selection` 6 筆）、`cli status/tests.rs`（7 筆）、`setup_token/tests.rs` 新增 SUB_ENV_GUARD（邏輯不變）、整合測試 `tests/auth_status.rs`（獨立 HOME tempdir、憑證檔 0600、status source=credential-store、金鑰值不出現在 JSON、logout 兩次皆 exit 0、回到未登入）。

註記：合併單說明 `login/tests.rs` 新增 9 筆單元測試，diff 實際為 6 筆，屬單文描述與程式的出入，非程式缺陷，不影響合入判定。

本審查為靜態審查（未執行 cargo）；`cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast`、`module_lint.py` 與端對端冒煙之判定由 CI／merge-guard 腳本另行執行。
