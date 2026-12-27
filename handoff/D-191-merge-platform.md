**Task ID:** D-191
**PR:** #906 https://github.com/wusung/oh-my-moda/pull/906
**分支：** D-191-swe-20262533
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-191-swe-20262533
**Head：** 0155db42566da9c5f96203c18f32ca1bf095a6b5
**標題：** D-191: 專案設定檔的 autoMode 規則一律不採用
**開立：** task_pr.py 2026-12-27 21:05:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-191
**分支:** D-191-swe-20262533
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-191-swe-20262533
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-191-swe-20262533.md

**git log --oneline main..HEAD**
0155db425 D-191: 文件更新，專案層 autoMode 一律不採用
c2ca02bb1 D-191: 專案設定檔的 autoMode 規則一律不採用

**改動檔案與原因**
1. crates/oh-my-moda-config/src/settings/layer_merge.rs（改）：在 `merge_candidates` 的 `guard.strip`（D-117）之後呼叫 `project_auto_mode::strip`（D-191），在合併時排除專案層與 local 層的整個 `autoMode`，其他鍵不動；沿用 `project_mode_guard::is_project_file` 判定「同一個檔算使用者層」，不改該檔。
2. crates/oh-my-moda-config/src/settings/layer_merge/project_auto_mode.rs（新）：`strip(guard, layer, path, obj)` 移除專案層檔案的整個 `autoMode` 鍵；每個檔在 `settings` 類別的 debug log 寫一行（含絕對路徑、不含規則內容）；`debug::enabled_for("settings")` 為 false 時直接返回，不入去重清單；用 `std::path::absolute` 轉絕對路徑，失敗用原路徑；`Mutex<Option<HashSet<PathBuf>>>` 去重，鎖中毒以 `into_inner` 取回。內建 `mod tests { }` 單元測試（兩個：專案層移除、使用者層不碰）。
3. crates/oh-my-moda-config/src/settings/layer_merge/tests.rs（改）：尾端新增三個 D-191 單元測試（user 值勝出；custom --settings 照常採用；project autoMode 時 warnings 不含 autoMode：、permissions.deny 含 WebFetch、disable_auto_mode 為 GateValue::On）。
4. crates/oh-my-moda-cli/tests/it/main.rs（改）：依字母序加 `mod d191_project_auto_mode;`（在 d187_version_quiet 與 d195_name_on_divider 之間）。
5. crates/oh-my-moda-cli/tests/it/d191_project_auto_mode.rs（新）：整合測試，驗證 AC-067-06～10：專案層 autoMode 不採用（config 與 defaults 相同、critique 含「無需評估」）、其他來源（使用者層/managed/--settings/OMMD_SETTINGS_FILE）照常採用、同一個檔視為使用者層、debug log 含 3 行 ignored autoMode 且不含規則內容與無提示。測試改變環境變數與目前目錄，開頭 `crate::isolated::isolated!();`。
6. docs/usage.md（改）：除錯類別清單新增 `settings`；settings autoMode 節新增說明：autoMode 只採用使用者設定、--settings (OMMD_SETTINGS_FILE) 與 managed；專案的 .claude/settings.json、.claude/settings.local.json、ommd.json 一律忽略，資料夾已信任也一樣，忽略時只寫入除錯紀錄（D-191）。

**驗收條件（AC-067-06～10）**
- AC-067-06：project/.claude/settings.json、.claude/settings.local.json、ommd.json 各放四類標記規則，已信任與未信任資料夾：auto-mode config 輸出與 defaults 相同、不含標記；critique 表示沒有自訂規則、stub 0 次請求；--permission-mode auto 執行一次 Bash（互動、-p 各一次）分類器請求不含標記。
- AC-067-07：專案檔保留，規則分別放在使用者層、managed、--settings、OMMD_SETTINGS_FILE：config 含來源標記、不含專案檔標記；critique 請求只含該來源標記（分類器請求由 D-119 驗收）。
- AC-067-08：HOME＝工作目錄、規則在 ./.claude/settings.json：config 含該標記；--settings ommd.json 指定專案檔同樣含標記。
- AC-067-09：專案檔同時有 autoMode、permissions.deny、disableAutoMode: "disable"：deny 與 disableAutoMode 照常生效。
- AC-067-10：開 --debug-file：每個含 autoMode 的專案檔各一行 ignored autoMode（含路徑、不含標記）；stdout/stderr/互動畫面無提示；無 autoMode 時 0 行。

**本地驗證結果**
- cargo check --workspace --tests：通過（無 error）。
- cargo test -p oh-my-moda-config：d191 三個單元測試全部通過；d194_expansion_limits::copies_of_the_state 為 D-306 登錄不穩測試，重跑亦通過。
- cargo test -p oh-my-moda-cli --test it -- d191 d044 auto_mode：20 通過（含 d191 四個與 d044 四個），d044 斷言不變。
- module_lint（worktree 根目錄）：MODULE-LINT OK 1109，基準未調高。
- 完整 cargo test --workspace --no-fail-fast：已執行；d089_thinking 與 doctor 兩個失敗與 D-191 無關（分別為 thinking 預算與輸出格式規則）。

不做：$defaults 與各層串接（D-192）、auto-mode reset、分類器接線（D-119）。D-192 由 swe-ommd 並行，D-191 僅負責專案層與 local 層 autoMode 不採用。

**已合入：** PR #906 f0a9b0f787760ee65e0dfb4adc04d2b4f53e08d8（pr_merge.py）
