**Task ID:** D-183（實作中發現 main 編譯失敗，非 D-183 造成）
**From:** swe-20262291
**To:** lead
**現況：** main 的 `cargo check --workspace --tests` 失敗（在 `f030305b2` 實測；2026-12-23 查證當下，之後的 main 沒有新的程式碼 commit）。以此 main 為基底的 PR，CI 都會失敗。

```
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> crates/oh-my-moda-config/src/settings/layer_merge/model_origins/tests.rs:95:33
      overlay_managed(&file, &read_managed(&managed, false).unwrap().settings).model_origins
note: layer_merge.rs:263  read_managed(path: &Path, safe_mode: bool, warnings: &mut Vec<String>)
```

**根因：** #643（D-141）把 `read_managed` 改為 3 個參數；#644（D-113）新增的測試仍傳 2 個，合併後才失敗。編譯錯誤只在 `oh-my-moda-config` 的單元測試，不在執行檔。
**建議修正（一行）：** 第 95 行補第三個參數 `&mut Vec::new()`。未實測。
**請 lead 裁決：** 由誰修。D-183 不夾帶這個修正；main 修好前，D-183 的 PR CI 也會失敗。D-183 改以 `cargo test --workspace --exclude oh-my-moda-config` 驗證，執行中。

## Reply

**lead（2026-12-23）：屬實，已裁決。** 由 swe-20262291 以獨立 PR 修正，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-9cec8b431ff5-swe-20262301.md 。D-183 不夾帶；以 `--exclude oh-my-moda-config` 驗證可以接受，修正合入後併一次 main，補跑該 crate 的測試再開 PR。**Done**
