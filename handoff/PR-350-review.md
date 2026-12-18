**Task ID:** PR-350-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-004 的 PR #350（swe 分支 `D-004-swe-20261764`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 629c66510b26a2d07c5f1ec3e2203644487e5799
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-350/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-004 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-004-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-350/PR.diff | 165／55 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-350/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-350/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `629c66510b26a2d07c5f1ec3e2203644487e5799`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-350-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 629c66510b26a2d07c5f1ec3e2203644487e5799
**Review：** PASS

判定摘要：僅一任務 D-004（PR #350，head 629c66510b26a2d07c5f1ec3e2203644487e5799）。本 PR 未引用 REQ 編號，requirements/sa 中亦無 D-004／root_pane／ETXTBSY 相關需求，故 step 2 REQ 對照不適用。改動限於 crates/oh-my-moda-cli/src/instance.rs 與 tests/instance.rs（165＋／55－），無 scripts／hooks 改動、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證；自動檢查項目皆為「無」。

instance.rs：list_instances() 已從頂層 pane.get("pane_id") 改為解析 .result.root_pane（Value::Array 為 pane 陣列；Value::Object 視為單一 pane，與 start_instance 的 tab create 輸出一致；缺失則回落 .result.panes 或空陣列）。所有欄位取用皆經 and_then／unwrap_or，不存在 panic／unwrap 與錯誤吞沒；未刪除非任務相關的既有行為；新碼亦無除錯 eprintln！。start_instance 的 .result.root_pane.pane_id 維持不變。

tests/instance.rs：以 PATH 注入假 herdr 取代真實 herdr，全部九個測試移除 #[ignore] 並實際執行；install_fake_herdr 以 std::sync::Once 僅安裝一次，並以 .tmp 檔＋fs::rename 避免重複寫入導致 ETXTBSY。逐一對照假 herdr 輸出：list_instances 回 1 筆（pane_id wD:pFAKE、tab_label wD:t1、無 error）；start_instance("lead") 回 wD:pT／started；start_instance("swe-123") 回 wD:pAB／started；start_instance("invalid-label") 回含 "Invalid label" 的 error；stop_instance("wD:pFAKE") 回 stopped；stop_instance("invalid-pane") 回 error；restart_instance("wD:pFAKE") 回 restarted；logs_instance("wD:pFAKE") 回 2 行；logs_instance("invalid-pane") 回 error。預期 9/9 通過，符合驗收條件「tests/instance 9/9 ×5 穩定」。

判定：PASS，可由 platform 以 merge commit 合入 main。
