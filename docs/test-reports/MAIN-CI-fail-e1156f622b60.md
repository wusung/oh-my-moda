# MAIN-CI-fail-e1156f622b60 測試報告

## PR #891

分支 MAIN-CI-fail-e1156f622b60-swe-20262507，head 455ed829069e9cf6e6f223122fef44203bf84666，由 pr-merge.sh 以 merge commit 合入 main（5e0979612164aa4fbffd2700ad94f8e9492ca11b）。

MAIN-CI-fail-e1156f622b60：CI 失敗修正（d226_sandbox_links::repeated_swaps_never_reach_another_session）。修正 D-226 殘餘競態：ommd 啟動載入專案設定（ommd.json/ommd.yaml/ommd.yml/.claude/settings.*）之前，先把存在的符號連結設定檔登記進沙箱登記並鎖定目標；行程結束以 atexit 釋放（含 std::process::exit，不依賴 Drop）。新增 `Registry::forget_run()` 僅移除行程記錄、不還原連結；`launch_paths::apply()` 回傳登記 id，並在 `recover_links()` 之後、載入設定之前呼叫 `register_startup_settings()`。

```
RUN 52043297939 commit=455ed829069e9cf6e6f223122fef44203bf84666 branch=MAIN-CI-fail-e1156f622b60-swe-20262507
JOB changes success
JOB repeat-d197 skipped
JOB build-test success
JOB windows-build success
JOB fmt success
JOB lint success
JOB scripts-e2e success
JOB deps success
JOB release-bin skipped
BASE 52000055040 failed=0
CI NOREGRESS run=52043297939 base=52000055040 known=0
```

Build PASS / Test PASS（必要 job 全部 success；沒有 FAILED，沒有 BASEFAIL，known=0）。

本機測試（PR 說明所列，收尾時未重跑）：`cargo check --workspace--tests` 通過；`cargo test -p oh-my-moda-cli --test d226_sandbox_links --no-fail-fast`：22/22 通過；`repeated_swaps_never_reach_another_session` 重複 15 次皆通過；工作空間全測試通過；module_lint 通過。
