**Task ID:** PR-141-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-221 的 PR #141（swe 分支 `SA-221-swe-20261352`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** feab7cf5639d01f1405c5031fd4e922b43b1a851
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-141/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-221 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-141/PR.diff | 701／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-141/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-141/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `feab7cf5639d01f1405c5031fd4e922b43b1a851`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-141-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** feab7cf5639d01f1405c5031fd4e922b43b1a851
**Review：** PASS

SA-221 兩項退回缺陷已修正：(1) `AuthSource::None` 的 `method()` 現回傳 `CredentialMethod::None`（輸出 "none"），與 `loggedIn:false`、`source:"none"` 一致，符合 REQ-221 FR-221-06 的 `method` 值域（api-key｜oauth｜device｜none）；(2) `auth login` TTY 且未給 `--provider` 時列出可選 provider、`moda` 排第一且為預設、Enter 套用預設，不再靜默 `unwrap_or("moda")`，符合 FR-221-02；非 TTY 維持以 `moda` 預設。

其餘改動（credential model／store、auth manager、login／logout／status 子命令、CLI 註冊）與 REQ-221 M0-M2 一致：FR-221-05 登出冪等且不觸環境變數／設定檔；FR-221-06 `auth status` 僅輸出 `loggedIn`／`activeProvider`／`method`／`source`／`credentials`（非機密欄位，`CredentialView` 不含 secret），預設 JSON、未登入亦 exit 0、不發網路請求；NFR-221-01 secret 不進輸出／Debug（`<secret>`）；NFR-221-02 store 檔 0600、目錄 0700、temp+rename 原子寫入，寬權限警告並於下次寫入修正；FR-221-08 層級（settings model.api_key → 存檔 OAuth/device → 存檔 api-key → OMMD_AUTH_TOKEN／OMMD_API_KEY／MODA_API_KEY → none）與現行鏈相容；oauth/device 方法於此階段以明確錯誤拒絕。合併單所述 `cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast`（0 失敗；d018 PTY echo 兩案為既存無關失敗）、`module_lint` OK 134 均通過。

兩項小觀察（不阻礙合入，建議後續整理）：`commands/auth/args.rs` 為未納入模組樹的孤立檔，與 `commands/auth/mod.rs` 重複定義 `AuthCommands`；TTY 下讀取 API key 目前會回顯（合併單已列為 M0-M2 可接受的已知限制，驗收以非 TTY stdin 進行）。
