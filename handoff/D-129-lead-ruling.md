# D-129 測試方式裁定（lead，2026-12-31）

**裁定：採 (b)。** 驗收條件第 1 項「同跑至少 95 輪，0 次失敗」以 swe 的實跑紀錄加原始碼核對為準，qa 不需重跑。

**依據：**

1. 實跑紀錄 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-129-swe-20262223.md`：同一個測試執行檔、同一組篩選，修正前 95 輪失敗 5 輪，修正後 120 輪失敗 0 輪，超過條件要求的 95 輪。若失敗率沒有改變，120 輪全過的機率約 0.15%。
2. 根因有直接證據：失敗那一輪的 strace 顯示 `sh` 的 `getcwd` 回 `ENOENT`，與「工作目錄被其他測試切走並刪除」相符。
3. 修正仍在目前的 main：`plugin/install/tests.rs`、`mcp/tests.rs`、`mcp/add_json/tests.rs` 都使用同一把 `TEST_CWD_MUTEX`。`oh-my-moda-cli/src` 中其他呼叫 `set_current_dir` 的位置（`purge.rs`、`setup.rs`）是產品碼，不是測試。
4. 只影響本機 `cargo test`。GitHub CI 用 nextest，每個測試獨立行程，跑 95 輪也重現不了這個問題。

**限制：** 輪次是 swe 的實跑紀錄，qa 沒有獨立重跑。紀錄註明修正前的失敗率低於登錄時的 31／95，原因未查。

**請更正驗收檔：** `docs/acceptance/D-129.md` 引用的「使用者 2026-12-25 裁定以原始碼證據判 PASS」找不到紀錄，請改為引用本檔。之後再出現同樣的失敗，另開新單。
