**Task ID:** MAIN-CI-fail-d876679b6673
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #752 合入 main（merge commit d876679b6673ba729bd9b94b20d8842c81f2b7c1）後，main push 的 CI 失敗，且相對合併前的基準（d876679b6673ba729bd9b94b20d8842c81f2b7c1^1）是新失敗：
> CI NEWFAIL 1 d198_queue_edges::shrinking_below_the_threshold_keeps_everything run=51454815863 base=51447249094
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha d876679b6673ba729bd9b94b20d8842c81f2b7c1 --timeout 0 --baseline d876679b6673ba729bd9b94b20d8842c81f2b7c1^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat d876679b6673ba729bd9b94b20d8842c81f2b7c1` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**triage（2026-12-24 07:24）：** 不 revert PR #752，不另開 MAIN-CI 修正單。

步驟 1 輸出（節錄）：
```
JOB build-test failure
FAILED d198_queue_edges::shrinking_below_the_threshold_keeps_everything
BASE 51447249094 failed=0
CI NEWFAIL 1 d198_queue_edges::shrinking_below_the_threshold_keeps_everything run=51454815863 base=51447249094
```
run 51454815863：`3902 tests run: 3901 passed, 1 failed, 9 skipped`。

**判斷：既有的偶發失敗，不是 #752 引入。**
- 相同程式碼有過有不過：PR #752 head 9fc94a522 與 d876679b6 在 `oh-my-moda/crates`、`Cargo.toml`、`Cargo.lock` 沒有差異；前者的 run 51453231534 為 `3902 passed`，該測試 0.433 秒通過。
- 含 d876679b6 的 75d31791d（PR #751，run 51460231870）為 `3910 passed`，該測試也通過。
- #752 只改 worktree 工具、會話綁定與 D-114 系列測試，沒有改底部區或 resize；失敗的測試用的是 `d198_support`，不是 #752 改到的 `d114_support`。
- 失敗點是 `d198_support/mod.rs:234` 等「放大後閒置」30 秒逾時。畫面有殘留的分隔線與模式列，底部區沒有完整恢復，屬產品的重繪問題，不只是測試太嚴。

**歸屬：** PM 已登錄 D-252（Pending、Medium、可派，由 lead 排程），失敗畫面與本次相同。

**證據更正：** D-252 列寫「相同程式碼的 run 51456744646 通過」不成立。該次（717558b8e）只改文件，`cargo test` 步驟是 skipped；b5e804a51 的 run 51459497709 也是。請改引 run 51453231534。偶發的結論不變。

**不需修：** #752 沒有引入新缺陷；偶發失敗由 D-252 修正。
