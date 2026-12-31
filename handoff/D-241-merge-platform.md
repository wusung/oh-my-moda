**Task ID:** D-241
**暫緩合併：** lead 審查後補註解、測試與筆記（另加 commit）；完成後由 lead 解除
**PR:** #1104 https://github.com/wusung/oh-my-moda/pull/1104
**分支：** D-241-swe-20262784
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-241-swe-20262784
**Head：** d0daae680c63f2ce42df227c35fea23694bfb2d2
**標題：** managed 的 skills、context、checkpoint 逐鍵合併，保留下層其他鍵
**開立：** task_pr.py 2026-12-31 20:52:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-241: managed 設定的 `skills`、`context`、`checkpoint` 只寫一個鍵時，下層同一段的其他鍵都消失。

## 做法
- `crates/oh-my-moda-config/src/settings/layer_merge.rs`：
  - `LayerKeys::collect` 新增 `skills`、`context`、`checkpoint` 子鍵收集。
  - `overlay_managed` 從 `overlay!` 刪除三列，改呼叫 `sections::overlay`；加 `mod sections;`。
- 新增 `crates/oh-my-moda-config/src/settings/layer_merge/sections.rs`：
  - `skills.auto_load` 逐鍵覆寫；`skills.paths` 聯集去重，managed 空陣列不清除下層。
  - `context` / `checkpoint` 單一值鍵以 managed 為準。
- `providers` 不改程式（已依 id 逐筆取代，金鑰與端點來自同一層），現有 `provider_tests.rs::t11` 已涵蓋。
- `docs/usage.md` 補 managed 三段逐鍵合併說明（v0.12.0 起，尚未出版）。

## 測試結果
- 新增 `settings/layer_merge/sections/tests.rs` 14 測試：QUICK PASS (run 52967190521)
- `managed` 87 測試：QUICK PASS (run 52967376086)
- `provider` 87 測試：QUICK PASS (run 52967606394)
- `module_lint.py`: MODULE-LINT OK，baseline 未調高。

## Commit
4ed6b55ee (程式碼與測試)
d0daae680 (文件)

TASKPR OPEN
