**Task ID:** PR-334-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-078 的 PR #334（swe 分支 `SA-078-swe-20261729`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fd742d97c8aaf86cd991d1f27396401db3bd4b2d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-334/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-078 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-334/PR.diff | 22／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-334/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-334/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `fd742d97c8aaf86cd991d1f27396401db3bd4b2d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-334-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** fd742d97c8aaf86cd991d1f27396401db3bd4b2d
**Review：** PASS

本 PR #334（SA-078-swe-20261729）為純文件任務：僅新增 oh-my-moda/docs/notes/swe/SA-078.md 22 行（swe-20261729 Redo 與 swe-20261733 兩筆記），記錄 --startup-download 訊息漂移退回原因、根因（部署執行檔 @ 78bf1e5c 舊版，非原始碼缺陷）與教訓，無 crates/ 與 Cargo.* 淨變更，亦無程式碼異動。自動檢查確認無巢狀重複目錄、無備份暫存檔、無衝突標記、未觸碰 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑、無憑證。

REQ-021 核對：AC-021-01 原始碼 startup.rs:152 已印 `Startup files downloaded` 並 exit 0；AC-021-02 失敗輸出 `Error: failed to download startup files` 並 exit 1；AC-021-03 重試 3 次後非零退出；AC-021-04 SHA256 不符則 bail 且不寫檔。AC-021-01 實測 ❌ 係部署版與 main 版本不對等，需平台以 main 最新版重建並重驗，非此 PR 缺陷。cargo check / cargo test 全通過。無任務列為 FAIL，故無需列條目。
