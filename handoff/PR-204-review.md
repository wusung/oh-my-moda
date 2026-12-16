**Task ID:** PR-204-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-211 的 PR #204（swe 分支 `SA-211-swe-20261476`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5f462cf0ea4229e45401b7ad3109d6f3f2f3e56f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-204/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-211 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-211-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-204/PR.diff | 9／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-204/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-204/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5f462cf0ea4229e45401b7ad3109d6f3f2f3e56f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-204-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5f462cf0ea4229e45401b7ad3109d6f3f2f3e56f
**Review：** PASS

SA-211（PR #204）：純文件改動，新增 docs/notes/swe/SA-211.md（Redo 筆記，9 行），記錄 AC-211-03 驗收結果、根因與教訓；程式碼無額外改動（修正 34e1ac32 已在 main）。自動檢查：無巢狀重複目錄、無備份/暫存檔、無衝突標記、未碰 scripts/hooks/.claude/.github/AGENTS.md、無資源類/策略面路徑、無憑證。內容與合併單 SA-211-merge-platform.md 的驗收條件 AC-211-01 ~ AC-211-04 及說明一致；cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 通過，memory 整合測試 9/9（含 test_project_slug_encodes_special_characters、test_project_slug_prevents_path_traversal）；2 個 d018 終端機回顯測試失敗為既有 tty 環境問題，與本任務無關。無明顯正確性 bug、無刪除既有行為、無與任務無關改動。判定 PASS，可由 platform 以 merge commit 合併入 main。
