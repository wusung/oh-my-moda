**Task ID:** PR-1039-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-318 的 PR #1039（swe 分支 `SA-318-swe-20262696`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3c8dfbd670106ad300fd7dab2ab547fa24ad48e7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1039/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-318 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-318-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1039/PR.diff | 565／138 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1039/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1039/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3c8dfbd670106ad300fd7dab2ab547fa24ad48e7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1039-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3c8dfbd670106ad300fd7dab2ab547fa24ad48e7
**Review：** PASS

判定摘要：PR #1039（SA-318-swe-20262696，head 3c8dfbd670106ad300fd7dab2ab547fa24ad48e7）實作 REQ-296 第 1、2 批，符合該任務合併單與 REQ-296 驗收條件：`-p` 下 19 個指令（/agent /copy /exit /help /keybindings /login /logout /permission-mode /permissions /plan /quit /resume /run /skill /skill-doctor /statusline /tasks /teleport /usage-credits）印 `/<名稱> isn't available in this environment.`、結束碼 0、不執行、不送模型；`json`/`stream-json` 的 `result` 為同一句、`is_error` false、無 `local_command`；前面有空白、大小寫不符、未知名稱（`/nosuch`、`/pr-comments`、`/COST`、`/ hello`、`  /help`）仍當成一般訊息送模型，參數與後續行不影響判斷，`/run` 的命令不執行；`/permissions`、`/usage-credits` 改為不可用（PM 裁決 OQ-1），刪除 `print_permissions.rs`，`print_disabled.rs` 並入 `print_unavailable.rs`，`--disable-slash-commands` 由同一模組處理（審查指令仍視為技能、原文送模型）；尚未支援名稱寫進 `registry/unsupported.rs`，同名自訂命令／技能優先、safe mode 不看使用者定義；`usage.rs` `run_usage_credits()`/`usage_credits_output()` 移除 `-p` 參數，互動模式呼叫同步調整；`endpoint_trust` 以原文判斷並放行不可用指令，`-p` 的 `/usage`、`/cost`、`/stats` 仍在本機回答。

驗收條件核對：AC-296-01～AC-296-10 皆由新增 `tests/it/sa318_print_unavailable.rs`（測試表 1～12）與既有測試（sa027_、sa013_、d015_、d114_、sa100_、usage/tests.rs、registry tests）涵蓋；CI 於 head 3c8dfbd67 顯示 oh-my-moda-cli --lib 301 過 0 失（run 52714711767）、sa318_ 10 過 0 失（run 52711818436）、sa027_ 4 過 0 失（run 52714014837）、sa013_ 9 過（run 52712080832）、d015_ 5 過（run 52712429976）、d114_ 63 過（run 52713079633）、sa100_ 5 過（run 52712782273）、sa031_ 27 過（run 52714391108）、oh-my-moda-agent --lib 1376 過 0 失（run 52711405281）；先前失敗（172b7c63d agent、40a0c0424 sa027）係舊斷言，已隨本 PR 更新並重跑綠燈。

自動檢查（checks.md）：無 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源類／策略面路徑、無憑證；`docs/notes/swe/SA-318.md` 與 `docs/usage.md` 為任務相關文件，內容與 diff 一致。

備註：
- 結束碼與「不送模型」之判定參考 PR 記載的 CI 執行編號；本 tab 無網路工具，未獨立重跑 GitHub Actions，若推進器偵測到相關 CI 非綠，請以 CI 實況為準重判。
- `stream-json` 路徑不豁免於 `check_session_start` 的設定／端點載入，故無金鑰時 `ommd -p "/help" --output-format stream-json` 仍會先以結束碼 1 結束；text/json 路徑則不需金鑰即完成（符合 AC-296-09 與 NFR-296-01 的文字/json 路徑）。這是既有 stream-json init 行為，非 SA-318 退步。
- REQ-296 第 3 批（技能與自訂命令展開、FR-296-02 本機執行的其餘指令）屬後續批次，不在本任務範圍，不列為缺陷。
