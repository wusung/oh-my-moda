**Task ID:** PR-108-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-172 的 PR #108（swe 分支 `SA-172-swe-20261302`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5fb83094c2ca493a9510ee5e03faba5c3cc23681
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-108/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-172 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-108/PR.diff | 561／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-108/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-108/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5fb83094c2ca493a9510ee5e03faba5c3cc23681`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-108-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5fb83094c2ca493a9510ee5e03faba5c3cc23681
**Review：** PASS

判定摘要：PR #108（SA-172，head 5fb83094c2ca493a9510ee5e03faba5c3cc23681）實作 `permissions.blockReadsOutsideWorkingDirectories` / `permissions.blockWritesOutsideWorkingDirectories` working-directory 圍欄（REQ-172），並修正前兩輪 CI FAIL 的編譯型別缺陷（`block_decision_with_config` 對 `Result` 濫用 `？`；`block/tests.rs` `unset_no_change` match 手臂 `Value` / `&Value` 型別不一致）。head 5fb83094 已以明確 `match` 修正兩處，canonicalize 失敗 fail-closed 回拒絕訊息。

核對結果：
- block.rs：兩鍵自 user／project／managed 等全層載入，any-true-wins（`false` 不解除其他層 `true`）；非布林鍵僅警告忽略，不 fail-open；managed 解析失敗 fail-closed（FR-172-01/02/11）。
- `resolve_target` 做 canonicalize + symlink 解析，失敗 fail-closed 拒絕（FR-172-08/14）；`path_within` 元件邊界，`/work/proj2` 不屬於 `/work/proj`（FR-172-15）；glob 用 lexical normalize（FR-172-14）；純路徑比對，零寫入副作用（FR-172-16）。
- loop_.rs：`block_decision` 插在 `permission::decide` 之前（deny 同層、先於 allow/mode 放行；bypassPermissions 不繞過，FR-172-03/04/08）。
- 設定檔自我保護（FR-172-06）：blockWrites 時 `.claude/settings.json/.local.json`、`~/.claude/settings.json`、`$OMMD_SETTINGS_FILE`、`ommd.json/yaml/yml`、managed 檔均拒絕寫入，即使位於 cwd 內。
- 拒絕訊息單行、含設定鍵名、被拒路徑、解除方式，無憑證（FR-172-07/11/17）。
- block/tests.rs 185 行涵蓋 reads/writes 基本、any-true-wins、allow 不穿透、設定檔保護、canonicalize fail-closed、元件邊界、unset 鍵零差異（FR-172-18）、memory 讀取（OQ-8）。
- FR-172-09 讀取例外（`~/.claude/` 等 ommd 自用檔案）未實作：合併單已裁決等效路徑須由 Lead 盤點定稿，不自行猜測，保持 fail-closed 全拒絕、併入下一輪，與實作一致，不列為缺陷。
- 自動檢查無例外：無 scripts/hooks/.claude/.github/AGENTS.md 改動、無巢狀重複目錄、無備份/暫存檔、無衝突標記、無憑證、無資源/策略路徑；兩份 `docs/notes/swe/SA-172.md` 為任務相關 sweep 筆記。

編譯／測試最終以 GitHub Actions `cargo build --workspace` / `cargo test` / clippy / module_lint 為判定（本機 cargo 閘門擋下），本審查為靜態核對，不替代 CI 實測。
