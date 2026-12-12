**Task ID:** PR-81-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-208 的 PR #81（swe 分支 `SA-208-swe-20261265`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4daab805d7c962e8d9c5809404b7ed32b8524dde
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-81/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-208 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-81/PR.diff | 169／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-81/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-81/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4daab805d7c962e8d9c5809404b7ed32b8524dde`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-81-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4daab805d7c962e8d9c5809404b7ed32b8524dde
**Review：** FAIL
- SA-208｜實作缺陷｜jupyter.rs `create_session` 以 `let _ =` 丟棄 POST /api/sessions 回應且不檢查 HTTP 狀態碼（錯誤被吞掉），亦不將建立的 kernel_id 寫回 self.kernel_id，導致 `execute_cell` 永遠以 "default" 執行，FR-104-04「建立工作階段→執行單元格」流程斷裂。
- SA-208｜實作缺陷｜`start_server` 僅以 sleep 2 秒假設伺服器已啟動，未驗證埠可達，亦未從伺服器輸出解析 token；啟動時未帶 `--NotebookApp.token=` / `--NoAuth` 等認證參數，預設 Jupyter Notebook 會啟用 token 認證，後續 /api/sessions 與 /api/kernels/* 請求無授權資訊，極可能 403；base_url 硬編碼 127.0.0.1:8888。
- SA-208｜實作缺陷｜app.rs 啟動伺服器後立即 `std::process::exit(0)`，`JupyterKernel` 被 drop 時不會執行 `stop()`（`std::process::exit` 不執行 destructor），server 子行程將孤兒化；AC-104-05「正確關閉伺服器並釋放資源」無法透過 `--jupyter-kernel` 觸達。
- SA-208｜需求待釐清｜`execute_cell` 呼叫 `/api/kernels/{id}/execute` 並以 `cell_index` 作請求體，非標準 Jupyter REST API（標準為 websocket `/api/kernels/{id}/channels`），需確認與環境中 Jupyter／mock 伺服器的協定一致性。

總結：PR #81 完整對應 REQ-104 FR-104-01..05 與 AC-104-01..05 的程式碼對應，依賴 crate（reqwest/serde_json/tokio/anyhow）皆已存在且可編譯，亦無無關改動、未碰 scripts／hooks／AGENTS.md、無備份暫存檔亦無憑證；但上述實作缺陷屬明顯正確性問題，請退回 SA-208 原分支修正後重推，完成後再送 review。
