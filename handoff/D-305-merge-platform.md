**Task ID:** D-305
**PR:** #897 https://github.com/wusung/oh-my-moda/pull/897
**分支：** D-305-swe-20262524
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-305-swe-20262524
**Head：** b040f04f30cfabeda1c11bd540bcce5fd44d142b
**標題：** D-305: 整合測試合併為單一執行檔（tests/it + autotests=false）
**開立：** task_pr.py 2026-12-27 16:41:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-305
分支：D-305-swe-20262524
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-305-swe-20262524
派工單：handoff/independent-dev-20261227-swe-20262524.md

**大量刪除：** 測試檔純搬移（tests/*.rs → tests/it/），測試清單與合併前相同（見下）。

本次修正與原因：
- 上一版 CI 是測試編譯失敗（找不到 d172_support 等），已修正模組引用。
- 以 --exact 重新執行自己的測試仍用舊名稱，子行程會執行 0 個測試；改用含檔名前綴的完整名稱。
- 改變環境變數、目前目錄或只能設定一次的全域狀態的 19 個測試檔，開頭加 isolated!()（tests/it/isolated.rs），在子行程執行，並確認子行程輸出含 1 passed。CI 的 nextest 本來就每個測試一個行程；這是讓本機 cargo test 也正確。
- d194_expansion_limits 以 #[global_allocator] 計量整個行程，不能與其他測試共用，保留獨立執行檔（tests/d194_expansion_limits/main.rs，Cargo.toml 註明原因）。因此 config 有 2 個整合測試執行檔，agent、cli、mcp、model 各 1 個。
- 合併 main，main 對既有測試檔的修改都套用到 tests/it/ 的對應檔；main 新增的 d044_project_rules.rs 也移入 tests/it/（留在最上層不會被編譯）。

驗收條件：
- 每個 crate 1 個測試執行檔：達成，config 有上述 1 個例外。
- CI 與腳本的 --test 篩選同步：達成。
- 合併前後測試數量相同：以 PR #893 的 CI（run 52069064471）整合測試 2483 個，與新執行檔 --list 的 2487 個比對，沒有遺失；多的 4 個是原有的 #[ignore] 測試（CI 只列有執行的），另有 10 個 agent 測試的名稱多了 tool:: 前綴。
- CI 在 GitHub Actions 執行。
- 測試的斷言不變，沒有刪除測試，也沒有新增 #[ignore]。

本機測試：cargo test --workspace --no-fail-fast，5035 passed、3 failed、11 ignored。3 個失敗與搬移無關，重跑可通過：
- doctor_output_follows_format_rules：測試讀到本機真實的 ~/.claude/settings.json；HOME 改為空目錄時通過。
- copies_of_the_state：CPU 時間上限 1 秒，機器忙碌時超過；搬移前的執行檔在同一台機器上也會失敗。
- fr_315_01_color_depth_follows_the_environment：等到結尾文字就擷取畫面，回合結束列還沒印出；單獨重跑 3 次、並行 2 輪都通過。

純文件：否

git log --oneline main..HEAD：
992083778 D-305: 修正合併後的測試名稱與行程隔離
422113fcf WIP: D-305 temporary set-aside
8159043c0 D-305: 整合測試合併為單一執行檔（tests/it + autotests=false）

**已合入：** PR #897 5fcaff0ebe164ae5352e3f5f10eb71df282698c1（pr_merge.py）
