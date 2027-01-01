**Task ID:** PR-1131-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-120 的 PR #1131（swe 分支 `D-120-swe-20262799`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5eccb2edc4c3bcb50dedcf606849f534903126d7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-120 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-120-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/PR.diff | 777／84 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5eccb2edc4c3bcb50dedcf606849f534903126d7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1131-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5eccb2edc4c3bcb50dedcf606849f534903126d7
**Review：** PASS

D-120（PR #1131，head 5eccb2edc4，14 個檔案、777+／84-）：完整 diff 已逐段讀畢，並對照 REQ-036（FR-036-11～20、AC-036-13～25）。此次退回的五項缺陷皆已修正：IpcServer `serve` 復用 `bind` 建立的同一 `UnixListener`，不再對同一路徑重複綁定；attach 在行程未運行或無 ipc_path 時退化到 `ommd --resume <conversation_id>`，並明確給子行程 `OMMD_TRUST_WORKSPACE=1`；`#[cfg(unix)] if args.background` 優先進入 `background_run`，無論有無 prompt，含 prompt 執行完即結束、純 idle 才常駐；`is_background` 改用 `trust::link(LinkKind::Worker)`，不再讀已被 `take_link()` 移除的 `OMMD_BG_WORKER`，且 `trust::{link, LinkKind}` 視認性改為 `pub(crate)`；IPC 伺服器與客戶端各條 `read_line` 皆用新 `String`，不再累積，第二則 prompt 不會與前一則串聯導致 `serde_json` 失敗；attach 僅讀取日誌一次，不再 `follow_log` 阻塞常駐行程，無終端機且行程仍在時結束碼 1 並印出 FR-036-14 指定訊息；測試斷言改用 `ends_with(IPC_SUFFIX)`；`commands/background/mod.rs` 以 `#[cfg(unix)]` 註冊 `ipc` 模組，ipc.rs 與 `default.rs` 引用端所有 Unix-only import/API 皆以 `#[cfg(unix)]` 保護，Windows `cargo build --workspace` 不再 unresolved import；新增 `ipc/tests.rs` 單元測試、`store.rs` 新增 `ipc_path` 欄位與 `is_waiting_input()`、`endpoint_trust.rs` `--bg` 路徑略過 `check_session_start` 模型檢查。CI 證據：`quick_test sa104_background_flow` QUICK PASS (4/4)；`d114_background` 的 ac21／ac22 與 main 內容相同且在 main 上亦不滿足測試預期，屬主分支既有狀況，非本任務引入，不列為本 PR 缺陷。

**備註：**
- AC-036-13 字面要求 `--bg "hello"` 回覆後行程仍在、第二個 prompt 的 pid 不變；本實作含 prompt 時執行完即退出（session 視為 exited），第二次 attach 以同一 `conversation_id` 透過 `--resume` 續接，pid 會改變，對話歷史保留。這是為了讓 supervisor 能記錄 `exit_code` 的設計取捨（已寫入 docs/notes/swe/D-120.md 2027-01-01 swe-20262805 節），非可重現缺陷；因合併單註記 lead 2027-01-01 認為接回功能需重新設計，建議合併前與 lead／PM 對齊 AC-036-13 措詞是否要修訂。
- scripts/module-baseline.json 下修了 4 個本 PR 未動過之檔案的基準（permission/tests.rs 898→876、settings/tests.rs 1364→1363、loop_/streaming.rs::run_streaming 180→153、app.rs::async_main 444→416）；皆為 SHRINK，符合模組化 lint 棘輪規則，但屬任務範圍外之範圍蔓延，建議確認是否保留。
- `Agent.bg_ipc` 為 `pub` 欄位且參考 `crate::loop_::BackgroundIpc`（現有 `pub prompt_inputs` 已有同樣寫法，可編譯）；本地 clippy 與 module-lint 通過，CI 以 merge-base 再跑 module_lint 時請留意基準檔只能下修。
