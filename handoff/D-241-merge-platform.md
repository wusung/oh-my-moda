**Task ID:** D-241
**PR:** #1104 https://github.com/wusung/oh-my-moda/pull/1104
**分支：** D-241-swe-20262784
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-241-swe-20262784
**Head：** 8d31d90652da0a469c6bac055b1091e6c5850e89
**標題：** managed 的 skills、context、checkpoint 逐鍵合併，保留下層其他鍵
**開立：** task_pr.py 2026-12-31 20:56:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-241
分支: D-241-swe-20262784
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-241-swe-20262784
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-241-swe-20262784.md

git log --oneline main..HEAD:
8d31d9065 Merge branch 'main' into D-241-swe-20262784
4fb7cc447 D-241: 補供應商跨層測試，更正註解與使用說明
d0daae680 D-241: 補文件：skills/context/checkpoint 逐鍵合併說明與 D-241 筆記
4ed6b55ee D-241: managed 的 skills、context、checkpoint 逐鍵合併，保留下層其他鍵

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge.rs：LayerKeys::collect 新增 skills/context/checkpoint 子鍵收集；overlay_managed 從 overlay! 刪除三列，改呼叫 sections::overlay；加 mod sections;。
- oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge/sections.rs（新檔）：skills.auto_load 逐鍵覆寫；skills.paths 聯集去重，managed 空陣列不清除下層；context/checkpoint 單一值鍵以 managed 為準。
- oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge/sections/tests.rs（新檔）：14 測試，涵蓋各區段只寫一鍵保留下層其他鍵、明確預設值蓋過下層、null 保留下層、paths 聯集去重。
- oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge/provider_tests.rs：補供應商跨層測試，證明 managed 只定義 A 時，使用者層的 B 連同金鑰與端點保留；兩層都有 A 時整筆取自 managed，下層 apiKey 不會配上 managed 端點。
- oh-my-moda/docs/usage.md、docs/usage.md：多層設定與 managed 一節補 skills/context/checkpoint 逐鍵合併說明（v0.12.0 起，尚未出版）。
- docs/notes/swe/D-241.md（新檔，外層）：D-241 做法、測試結果與 QUICK PASS run 編號。

驗收條件:
- skills/context/checkpoint 逐鍵合併，保留下層其他鍵：sections::overlay 已實作；14 測試全部通過（QUICK PASS run 52967190521）。
- skills.paths 聯集去重，managed 空陣列不清除下層：已測試通過。
- managed 明寫預設值蓋過下層；null 鍵保留下層：已測試通過。
- providers 不改程式（依 id 逐筆取代，金鑰與端點來自同一層）：provider_tests 新增跨層測試，managed 88 與 provider 87 測試皆 QUICK PASS。
- module_lint.py：MODULE-LINT OK，baseline 未調高。
- quick_test.py check oh-my-moda-config：QUICK PASS。

純文件：否
純設定：否
大量刪除：否（净增 220 行，無 crates 淨刪超過 150 行）

TASKPR OPEN

**暫緩合併：** lead 審查後補註解、測試與筆記（另加 commit）；完成後由 lead 解除
