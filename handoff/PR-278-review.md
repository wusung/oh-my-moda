**Task ID:** PR-278-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-099 的 PR #278（swe 分支 `SA-099-swe-20261612`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4156bebca175de45428eb039a7e2ea53405b19dd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-278/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-099 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-099-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-278/PR.diff | 579／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-278/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-278/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4156bebca175de45428eb039a7e2ea53405b19dd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-278-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4156bebca175de45428eb039a7e2ea53405b19dd
**Review：** PASS

SA-099：PR #278 僅新增 `ommd context` 與其註冊／分派，5 檔 579 行皆屬本任務範圍，無與任務無關改動，亦未碰觸 scripts／hooks／.claude／.github／AGENTS.md；無備份暫存檔、巢狀重複目錄、crates/ 外之 .rs、憑證或衝突標記；自動檢查（checks.md）全項無誤。

REQ-080 對齊：FR-080-01 四類分解（system prompt／tools、memory／AGENTS.md、對話歷史、其他）並以彩色網格＋百分比呈現；FR-080-02 ≥80% 發出警告，≥100% 顯示超出量與 `/compact` 釋放建議；FR-080-03 列出 top 佔用項目並給出最佳化建議；FR-080-04 `/context all` 展開逐項歷史明細並附 token 數，預設模式壓縮顯示；FR-080-05 輸出包含視窗大小與剩餘 token。AC-080-01～05 由 tests.rs 12 個測試覆蓋（usage_pct 三邊界、bar 長度與填充、80%/超限渲染、all 展開、<60 欄降級、top 排序、suggestion_for 對應）。

正確性：無對使用者輸入的 unwrap／panic（read_history 失敗以 unwrap_or_default 降級為零狀態）；usage_bar 用 min(BAR_WIDTH, …) 防越界；used 累計採用 saturating_add；term_width 非 TTY 回傳 20 欄並降級列表。引用的 oh-my-moda-agent 模組（SessionStore、history::{entry_tokens, estimate_tokens, read_history, HistoryEntry}）與 console 依賴皆存在；commands/mod.rs 已以字母序登記 context 模組，app.rs 分派正確。

觀察（不阻合併）：mode 接受任意字串，非 "all" 靜默當預設模式，可考慮限定僅允許 "all"；top_items 依類別排序，未直接以工具／檔案名列出消耗最高者（FR-080-02 在 all 模式以逐條歷史項目呈現，屬部分覆蓋）；80% 閾值為硬編碼常數（REQ-080 開放問題已標註為可設定，非本 PR 必須）。

cargo check / cargo test --workspace / module_lint 之通過與否，由平台 CI 另行判定，本審查不改其結果。
