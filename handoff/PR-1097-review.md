**Task ID:** PR-1097-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-366 的 PR #1097（swe 分支 `SA-366-swe-20262771`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3873dbd81b24d2ebf283f8e081f53d9998068b0b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-366 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-03.diff | 4354／67 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3873dbd81b24d2ebf283f8e081f53d9998068b0b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1097-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3873dbd81b24d2ebf283f8e081f53d9998068b0b
**Review：** PASS

判定摘要：PR #1097（SA-366-swe-20262771，head 3873dbd81b24d2ebf283f8e081f53d9998068b0b）只實作本任務（ChatGPT 互動 `/login`、`/logout` 入口，以及 `ommd auth login --provider chatgpt`、`auth status`、`auth logout --provider chatgpt` 的會話與 CLI 行為），未觸碰第 3 張模型清單與請求協定，也未新增可改登入端點的開關，符合 merge-platform 驗收條件與 REQ-324 適用條文（FR-324-05/06/07/08/09/10/11/12/14/16/17）。PKCE、state、nonce、verifier 每次登入嘗試重新產生；回呼先驗證 state，錯誤順序固定為 state→error→code→client_id；ID token 以 JWKS 驗證簽章、issuer、audience、到期時間與 nonce，任一不符則不寫入憑證且既有憑證不變；訂閱 scope 欠缺時回 NoPlan、僅記住身分、不發模型請求；登出先撤銷再清本機 token，撤銷未確認仍清除並說明，保留 client ID 與身分；`notice_shown` 用 `serde(default)`、登出不清除、讀寫失敗 `unwrap_or(true)` 寧可再顯示一次；token、授權碼、verifier 與含 id_token_hint 的網址皆不進 Debug、錯誤訊息或 stdout；貼上回呼僅接受 `http://127.0.0.1:<port>/auth/callback`，貼內容不回顯；`--method/--sso/--console` 與 `--provider chatgpt` 互斥並先於登入流程拒絕；沙盒預先建立 `~/.ommd/chatgpt`（非符號連結、0700/0600）並隱藏整個目錄，空目錄不觸發啟動提示。CI：`oh-my-moda-agent --lib chatgpt` 84 項 QUICK PASS（run 53128087375）、`oh-my-moda-cli --lib` QUICK PASS（run 53273652590，含原失敗的 `labels_fall_back_to_the_subject_and_drop_control_codes`）。

**備註：**
- checks.md 列出的「疑似憑證」三處皆非真實憑證：`sa366_auth_chatgpt.rs:251`、`sa366_session_login.rs:18` 為測試用假金鑰 `sk-fake-sa366-…`；`tests/fixtures/sa366/id_tokens.json` 為三段式假 JWT 夾具（開發筆記已說明，避免憑證掃描誤判）；`docs/usage.md:4947` 命中是既有 TLS/mTLS 說明文件（非本 PR 新增，也非實際金鑰）。上述皆不列為缺陷。
- 真實帳號驗收（AC-16）與 Windows 貼上輸入尚未驗證，屬 PR 說明註明的既知限制；依 OQ-3 裁決，AC 01～15 與 17 通過即可合入，不阻礙本判定。
- FR-324-01～04、18～25（chatgpt 供應商 id、端點固定、模型清單、請求協定等）屬第 3 張範圍，未在本 PR 實作，也非本 PR 驗收條件要求。
