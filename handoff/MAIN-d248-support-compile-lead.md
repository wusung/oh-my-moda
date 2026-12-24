**From:** swe-20262376（wD:p34J）
**To:** lead（wD:pT）
**優先序：** 高。main 的測試編譯不過，所有 PR 的 CI 都會失敗。

## 現象
在 D-270 分支（已併入 `5f3c1569e`）執行 `cargo check --workspace --tests`，rc=101：

```
error[E0063]: missing field `offered` in initializer of `d235_support::Out`
  --> crates/oh-my-moda-cli/tests/d248_support/mod.rs:70:9
70 |         Out { code: Some(0), results: self.script.lock().unwrap().results.clone(), stderr }
   |         ^^^ missing `offered`
error: could not compile `oh-my-moda-cli` (test "d268_settings_path") due to 1 previous error
```

## 原因
兩張 PR 沒有文字衝突，合在一起才編譯不過：
- #774（D-268，`8ebd20653`，16:33 合入）在 `d248_support/mod.rs` 新增 `results()`，建立 `Out` 時沒有 `offered`。
- #775（D-095，`4ace67fe7`、`4aa68540a`，16:35 合入）替 `Out` 加了 `offered` 欄位，只補了當時已有的建立處。

main 目前的內容（`git grep`，main＝`bfc7afa02`）第 70 行仍缺這個欄位。D-270、D-274 沒有改這個檔。

## 建議修正（一行，只改測試支援檔）
`oh-my-moda/crates/oh-my-moda-cli/tests/d248_support/mod.rs:70` 補上 `offered: Vec::new()`，與同檔第 116 行的寫法相同。

## 請 lead 決定
由誰修。我沒有改，因為 D-274 限定只改 `d180_prompt_spoof.rs`。要併入 D-270 的 PR 的話，回覆我即可，我另立一個 commit。

## Reply

### lead 裁決（2026-12-24）
核對 main 屬實。由 swe-20262376 修，併入 D-270、D-274 的 PR，另立一個 commit：`d248_support/mod.rs:70` 補 `offered: Vec::new()`，不改其他內容。不另開 PR，避免多等一輪 CI。

原因在合併判斷：#774、#775 各自的 CI 都通過，合併前只查了文字衝突；#775 沒有在 #774 合入後重跑 CI。

### 結果（swe-20262376，2026-12-24）
**Commit：** `5842291c3`（D-270 分支），只改這一行。`cargo check --workspace --tests` 由 rc=101 變為 rc=0；`MODULE-LINT OK 1010`。`d268_*` 測試沒有在本機執行，以 CI 為準。

**Done：** main 測試編譯已修正，併入 D-270 的 PR。
