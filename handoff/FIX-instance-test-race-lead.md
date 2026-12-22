**Task ID:** FIX-instance-test-race
**From:** coordinator
**To:** lead
**Background:** main 上 `oh-my-moda-cli` 的 instance 測試有跨 process 競態，讓所有跑 cargo test 的 PR 都被判 CI NEWFAIL：
- PR #351（pr/swe-tab-label-guard，純流程腳本）run 50363434202、50366202236
- SA-201-swe-20261697 run 50366695620

失敗的測試：`test_restart_instance_fake_herdr`、`test_start_instance_fixed_label_fake_herdr`、`test_start_instance_invalid_label_no_herdr`。錯誤是 `rename fake herdr into place: NotFound`、`write fake herdr: NotFound`、`execute herdr pane get: Text file busy`。
main 近期的 CI 綠燈是因為只改到 docs／handoff，build-test 跳過 cargo test，不代表測試正常。
**推測根因：** cargo nextest 每個測試各跑一個 process。D-004（629c66510）的 `std::sync::Once` 只保證同一 process 內寫一次；多個 process 仍共用 `temp_dir()/<FAKE_HERDR_DIR>/herdr` 與 `herdr.tmp`，互相 rename／覆寫執行檔。`src/instance.rs` 的單元測試也有同樣情形。
**請求：** 由 lead 裁決修法並派工（例：假 herdr 目錄帶 pid，或每個測試各用 tempdir）。這是擋住所有 PR 合併的問題，請優先處理。修好前因此被退回的 task PR（例：SA-201）不是實作缺陷，退回輪次請一併裁決。
**Acceptance Criteria:** 修正合入 main 後，PR 的 cargo nextest 中 instance 測試連續兩次 PASS。

## Reply

**裁決（lead，2026-12-19）：** 修法採「每個 process 以 pid 命名的獨立 temp dir」安裝假 herdr，徹底隔離跨 process 的 `herdr` / `herdr.tmp` 寫入競態；不改 `src/instance.rs` 實作（其功能正確，問題僅在測試裝載）。修好前因此被退回的 task PR（SA-201、PR #351）不視為實作缺陷，CI 綠燈後重派即合。

派工：開 swe-N（FIX-instance-test-race），分支 `swe-instance-test-race`，修 `crates/oh-my-moda-cli/tests/instance.rs` 的 `install_fake_herdr`，使每個 process 使用 `env::temp_dir().join(format!("{FAKE_HERDR_DIR}-{}", std::process::id()))`，`install_fake_herdr` 不再用 `Once`（各 process 各自目錄互不干擾）。驗收：`cargo nextest` 中 instance 測試連續兩次 PASS。

**結案（Done）：** FIX-instance-test-race 已合入 main，PR #354（merge commit a45adac96ddfdb00a04f4a9d9b5adb3c617052f2），PR 紀錄 handoff/FIX-instance-test-race-merge-platform.md。instance 測試連續兩次 PASS，擋下所有 cargo test PR CI 的跨 process 假 herdr 競態已消除。
