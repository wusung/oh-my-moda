# MAIN-CI-fail-e1156f622b60 QA 紀錄

## PR #891

- ✅ Review：PASS（PR-891-review.md，head 455ed829069e9cf6e6f223122fef44203bf84666；靜態審查，未自行執行 cargo）
- ✅ Merge-guard：由 pr-merge.sh 在合併前檢查，PR MERGED #891 5e0979612164aa4fbffd2700ad94f8e9492ca11b
- ✅ CI：`CI NOREGRESS run=52043297939 base=52000055040 known=0`

內容：MAIN-CI-fail-e1156f622b60：CI 失敗修正（d226_sandbox_links::repeated_swaps_never_reach_another_session）。修正 D-226 殘餘競態：ommd 啟動載入專案設定（ommd.json/ommd.yaml/ommd.yml/.claude/settings.*）之前，先把存在的符號連結設定檔登記進沙箱登記並鎖定目標；行程結束以 atexit 釋放（含 std::process::exit，不依賴 Drop）。新增 `Registry::forget_run()` 僅移除行程記錄、不還原連結；`launch_paths::apply()` 回傳登記 id，並在 `recover_links()` 之後、載入設定之前呼叫 `register_startup_settings()`。

合入前退回紀錄：CI FAIL（run 51988601857，d226_sandbox_links::repeated_swaps_never_reach_another_session，約 1/30 間歇失敗，第 2 次以上出現，不得以偶發結案）。修正後重推，CI 通過。

驗收：已達所有驗收條件。`cargo check --workspace--tests` 通過；`cargo test -p oh-my-moda-cli --test d226_sandbox_links --no-fail-fast`：22/22 通過；`repeated_swaps_never_reach_another_session` 重複 15 次皆通過；工作空間全測試通過；module_lint 通過。

使用教學：無（本 PR 僅沙箱連結登記競態的內部安全修正，無新增使用者入口，故 docs/usage.md 不新增教學）。

備註：
- registry.rs `forget_run()` 文件註解第二行以 `//` 開頭而非 `///`，doc comment 提前中斷，不影響編譯，僅為文件呈現問題（列於 PR-891-review.md 備註）。
- `launch_paths::apply()` 回傳的 `startup_id` 在 main.rs 呼叫端未被使用；登記清理由 `register_startup_settings` 內的 atexit 處理，行為上無問題（列於 PR-891-review.md 備註）。
- 本任務未引用 REQ 編號，無需對照需求文件。

對應測試報告：docs/test-reports/MAIN-CI-fail-e1156f622b60.md
