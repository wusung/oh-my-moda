**Task ID:** PR-1097-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-366 的 PR #1097（swe 分支 `SA-366-swe-20262771`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8e8929e9285719d78ba8c93f0d7b12ad8b01229b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-366 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-03.diff | 4347／66 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8e8929e9285719d78ba8c93f0d7b12ad8b01229b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1097-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8e8929e9285719d78ba8c93f0d7b12ad8b01229b
**Review：** PASS

SA-366（PR #1097）：實作 `oh-my-moda-agent` 的 `auth/chatgpt` 程式庫（授權網址、PKCE、回呼檢查、JWKS ID token 驗證、換取/更新/撤銷 token、帳號保存與 `notice_shown` 旗標）、CLI `ommd auth login/logout/status --provider chatgpt`、互動模式 `/login` `/logout`，以及沙盒對 `~/.ommd/chatgpt` 的隱藏與預先建立。端點為 OpenAI 固定常數、不讀設定或環境變更，符合 FR-324-02；token/授權碼/verifier 不進 Debug 與錯誤訊息，符合 FR-324-17；`notice_shown` 持久化、登出不清除、讀寫失敗 `unwrap_or(true)`，符合 FR-324-12；沙盒隱藏整個 `chatgpt` 目錄並啟動前建立，符合 FR-324-13 導論與 docs/usage.md 沙箱表。`cargo test`（agent chatgpt 84 項、cli labels）與 merge main 的衝突解決（main.rs `// d420`、`// sa415` 各保留一份）皆已於 PR 說明所示 run 通過。

FAIL 清單：無。各驗收條件（AC-01～15、17）均由程式庫與 CLI 測試涵蓋；AC-16 真實帳號驗收屬既知限制，PR 說明已註明「未以真實帳號驗證」，依 OQ-3 裁決不阻塞合入。

**備註：**
- checks.md 列出的 `sa366_auth_chatgpt.rs:251`、`sa366_session_login.rs:18`（openai-key）與 `docs/usage.md:4906`（private-key）：前兩者為測試用假常數（FAKE-CHATGPT-TOKEN / sk-fake-sa366-…），非真憑證；`docs/usage.md:4906` 為既存內容，本 PR 三處 hunk 均不在第 4906 行，未觸及，均不列為 FAIL。
- `tests/fixtures/sa366/id_tokens.json` 為測試夾具，JWT 分三段存放，避開憑證掃描誤判；與 checks.md「預期會出現、不算問題」一致。
- PR 不涉及第 3 張（模型清單、請求差異、錯誤處理與顯示），PR 說明與「尚未做」一節已說明，不屬本批驗收範圍。
