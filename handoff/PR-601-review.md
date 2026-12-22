**Task ID:** PR-601-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-115 的 PR #601（swe 分支 `D-115-swe-20262207`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bbb103c70a1d21655376bdff80180d80a83c09ff
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-601/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-115 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-115-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-601/PR.diff | 571／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-601/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-601/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bbb103c70a1d21655376bdff80180d80a83c09ff`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-601-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** bbb103c70a1d21655376bdff80180d80a83c09ff
**Review：** PASS

審查方式：讀完整份 diff，並以 worktree 原始碼對照呼叫端與重試分類；未執行測試，測試結果採 PR 說明，由 CI 判定。

規格：`may_follow` 符合 FR-292-10（同主機、同埠、未降級，另允許同主機 http:80 → https:443）；每一跳與原始請求比較，上限 10 跳。

涵蓋範圍：anthropic（messages、`list_models`）與 moda 都經 `ClientTimeouts::build_client()` 套用政策；模型上限查詢在 moda 路徑沿用該 client，並有跨主機測試；`--file` 下載改用 `model_client()`。`tls::client_builder()`／`tls::client()` 未改，不帶金鑰的請求行為不變。

不重試：`describe` 在包成 `TransportError` 前回傳 `RedirectRefused`，`retry/classify.rs` 對此型別回 `None`；測試固定 POST 只送 1 次。錯誤訊息只含協定、主機與埠。

測試對應 AC-292-18 與派工單 AC 1～6。`docs/notes/swe/D-115.md` 是派工單要求的筆記，未見與任務無關的改動。

不影響判定的備註：model crate 測試綁定 127.0.0.2，在預設未設定該位址的平台（如 macOS）會無法綁定；Linux 不受影響。PR 已載明 http:80 → https:443 轉址後 Bearer 會被移除而認證失敗，不會外洩金鑰。
