**Task ID:** PR-1202-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-448 的 PR #1202（swe 分支 `SA-448-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f74f6064613e07749db3acf8588bffc669141746
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1202/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-448 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-448-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1202/PR.diff | 469／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1202/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1202/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f74f6064613e07749db3acf8588bffc669141746`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1202-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f74f6064613e07749db3acf8588bffc669141746
**Review：** PASS

SA-448（PR #1202，head f74f606461，8 檔，新增 469／刪除 2）：`-p` 收到不存在的斜線命令時原文照送模型並在開頭附 system-reminder，結束碼 0。改動僅在 `-p` 路徑：新增 `oh-my-moda/crates/oh-my-moda-cli/src/commands/default/print_unknown.rs`（邊界判斷與 reminder 文字）；`default.rs` 僅加 `mod print_unknown;` 與一次 `print_unknown::handle(...)` 呼叫，於 `structured_output::run_turns` 送模型前預pend `prompt_text`；`--disable-slash-commands`、`--safe-mode`、`stream-json` 與互動模式皆不附提醒。新增整合測試 9 函（`sa448_unknown_slash_command.rs`）並依字母序註冊於 `tests/it/main.rs`；將 SA-318 測試中的 `/nosuch a`、`/nosuch hello`、`/pr-comments` 移出「原文送出」清單（SA-448 新行為為附提醒）。`docs/usage.md` 與 `docs/notes/swe/SA-448.md` 補說明與筆記。

核對：
- 驗收條件：merge 单記載 `cargo check`、`module_lint`、`cargo test ... sa448_` 9 passed／0 failed、`sa318_` 38 passed／0 failed；工作目錄乾淨，分支 `SA-448-swe-20262796`。CI build/test/lint 與 merge-guard 由腳本另判，本審查不以此為 FAIL 依據，亦不在本單覆蓋。
- REQ 對齊：REQ-296 FR-296-04／06（只有 CC 與 ommd 都沒有的名稱才當成一般訊息）與 REQ-314 末節 boundary table 一致：附提醒者為 `/zzz`、`/zzz a`、`/ZZZ a`、`/zzz:sub a`、`/zz_9-a b`、`/zzz` 換行後、`/Init`；不附提醒者為前置空白/換行、非 `/` 開頭、首段含第二個 `/`、現有路徑、`.md`/`,`/非 ASCII/全形/空段、`//`、`!zzz` 等；提醒文字與 CC 2.1.358 實測一致（可用清單先列 `user-invocable: true` 使用者技能，不列 `user-invocable: false`；`--safe-mode` 不列使用者技能）。
- 正確性：無對使用者輸入的 unwrap/panic、無錯誤被吞掉、無刪除既有行為、無與任務無關改動、無 scripts／hooks／.claude/.github/AGENTS.md 改動、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證（自動檢查標記 docs/usage.md:4885 `private-key` 係預存內容，不在此 PR 新增區間）。
- merge-guard：task PR 未碰 handoff/（SA-448-lead.md 已於前一輪 `git checkout main --` 還原）。

### 備註：
- `print_unknown.rs:59` 的 `name.starts_with(cname)` 前綴比對是區分大小寫的，與同處 `cname.to_ascii_uppercase() == name_up` 的相等比對不一致（例如 `/CODE-REVIEWX` 會附提醒，`/code-reviewx` 不會）。屬設計邊界而非可重現錯誤結果（輸入／狀態→錯誤結果），故 PASS 時記錄；若 lead 要求可統一改為不敏感。
- 本審查只讀，未在本機執行 cargo（cargo-limit 閘門，本機不跑 cargo），亦未取得此 head 的 CI 執行結果；編譯與測試判定由 CI 腳本與 merge 单驗收條件另行判定。
