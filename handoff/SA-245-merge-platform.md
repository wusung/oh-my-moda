**Task ID:** SA-245
**PR:** #147 https://github.com/wusung/oh-my-moda/pull/147
**分支：** SA-245-swe-20261360
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-245-swe-20261360
**Head：** 029edfd860e7d50465ae15c34dd66e84f5c311f4
**標題：** SA-245: 自動模型切換（保險絲標記為密碼分析，修正重試落回錯誤處理並補測試）（重推 PR #147）
**開立：** task_pr.py 2026-12-15 08:51:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-245
分支: SA-245-swe-20261360
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-245-swe-20261360
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-245-swe-20261372.md（接手 swe-20261368 後的修正單）

git log --oneline main..HEAD:
029edfd8 SA-245: 修正保險絲替代模型重試失敗時未落回既有錯誤處理，並補 AC-245-01/02 generate_with_fallback 測試
6398e071 SA-245: 壓縮 baseline 內超標檔，回到 module_lint 基準以下；補交 swe-20261368 筆記
be82e6ac SA-245: 記錄 CI lint 失敗根因與本輪筆記（module_lint baseline 變大，需 lead 裁決）
f8b2551b SA-245: 自動模型切換（REQ-245，保險絲標記為密碼分析）

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs：generate_with_fallback 的保險絲分支，替代模型重試失敗時將原始錯誤寫入 turn.failures 並嘗試後續 fallback 鏈候選（chain 為空則落回原始錯誤），不再直接回傳替代模型錯誤（修正 review agent 缺陷 1）。
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/tests.rs：新增 safeguard_cryptanalysis_switches_to_alternative 測試，透過 generate_with_fallback 觸發 HttpCryptanalysis 並斷言 Fable 5.2→5.1、Opus 5.5→5 重試取得回應（覆蓋 AC-245-01/02，修正 review agent 缺陷 2）；移除等量說明性單行註釋，行為不變，維持 975 = 基準。
- scripts/module-baseline.json：下修 loop_.rs 1374→1373、invoke 233→218（僅下修，不調高基準）。
- docs/notes/swe/SA-245.md：補 2026-12-15 swe-20261372 筆記（結果／根因／教訓）。

本次修正與原因:
PR #147 review agent FAIL（head 6398e071）指出兩個實作缺陷：
1. 保險絲替代模型重試失敗時未落回既有錯誤處理：`loop_.rs` `Err` 分支以 `Err(err2) => return Err(err2)` 直接回傳替代模型錯誤，未將原始錯誤寫入 `turn.failures`，亦不嘗試後續 fallback 鏈候選。
2. AC-245-01／AC-245-02 缺乏測試證明：`loop_/tests.rs` 僅新增 `MockOutcome::HttpCryptanalysis` 變體與 `ScriptedModel` 回應分支，並無測試透過 `generate_with_fallback` 觸發並斷言密碼分析訊號會以替代模型重試並取得回應。

本輪修正上述兩個缺陷，並保持 module_lint 基準以下（loop_.rs 1374、tests.rs 975，不調高基準、不搬移檔、行為不變）。修正與筆記同一個 commit。

驗收條件:
- cargo check --workspace --tests：通過（本地實測，exit 0）
- cargo test --workspace --no-fail-fast：全綠（0 failed，本地實測，exit 0）
- module_lint：MODULE-LINT OK 132（exit 0）

不合併、不移除 worktree。
