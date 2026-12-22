# MAIN-CI-fail-7f61bcab4065 swe 筆記

## 2026-12-21 swe-20262087

結果：main push 50372261702（commit 7f61bcab4065）CI 於 `instance::test_logs_instance_fake_herdr`（crates/oh-my-moda-cli/tests/instance.rs）失敗；退回修正。驗收：`cargo test -p oh-my-moda-cli --test instance --no-fail-fast` 含該測試通過；`cargo check --workspace --tests` 通過；workspace 全測試通過；已 commit 可開 task PR。

根因（初步假設）：`install_fake_herdr()` 用 `env::set_var("OMMD_HERDR_CMD", ...)`，而 `herdr_cmd()` 用 `env::var("OMMD_HERDR_CMD")`；cargo 測試預設多執行緒並行，`set_var` 與 `var` 跨執行緒無同步，CI 環境下 `env::var` 可能讀到錯誤/空路徑，導致 `Command::new` 指向不存在的 herdr，`output()` 傳回 Err，被 `expect("Failed to execute herdr agent read")` panic 而測試失敗。

教训：測試中跨執行緒共用的全域環境變數必須串行化（mutex 鎖住 install 與後續 instance 呼叫的整段），或不使用全域 env 傳遞 herdr 路徑；CI 並行下不可假設 env var 獨立。
