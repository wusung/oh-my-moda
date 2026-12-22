# MAIN-CI-fail-76e62cc69c36 筆記

## 2026-12-23 swe-20262257

**結果**：main 的 lint 失敗（handoff/MAIN-CI-fail-76e62cc69c36-verify-fail.md）：`VIOLATION file oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs 1170 > 基準 1166`、`MODULE-LINT FAIL 1`。

**根因**：#605（SA-305）讓 `loop_.rs` 增加 4 行，分支上的基準是 1174，PR 的 lint 通過；#603（D-117）已把 main 的基準下修為 1166。兩邊各自通過，合併後才超標。

**教訓**：
- 改到基準內的檔案時，推 PR 前先併入最新 main，再跑 `module_lint.py`；分支單獨通過不代表合併後通過。
- 對超標檔淨增行數的功能，先把同段邏輯拆到 `loop_/` 子模組，不要靠基準的餘裕。

### 併入 main 後的第二個失敗

**結果**：`error[E0308]: mismatched types`（`classifier/tests.rs:360`），`oh-my-moda-agent` 的測試無法編譯；lead 裁決併入本 PR。

**根因**：#609（SA-180）把 `classifier_gate_inner` 的 `model_name` 改為 `&str`，#611（D-125）新增的測試仍傳 `Some("mock")`；各自通過，合在一起才編譯失敗。

**教訓**：改函式簽名的 PR，合併前要在併入最新 main 的樹上跑 `cargo check --workspace --tests`。
