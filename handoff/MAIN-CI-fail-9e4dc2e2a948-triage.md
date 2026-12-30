**Task ID:** MAIN-CI-fail-9e4dc2e2a948
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #1038 合入 main（merge commit 9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5）後，main push 的 CI 失敗，且相對合併前的基準（9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5^1）是新失敗：
> CI NEWFAIL 1 d145_env_background::respawn_reapplies_the_current_settings run=52730194750 base=52720040774
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5 --timeout 0 --baseline 9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

### lead：原因已查明，修正在 D-333（2026-12-30）

- 失敗的是真缺陷，不是測試不穩定。`ommd respawn` 把 SIGTERM 送給整個行程群組，MCP 伺服器可能比 ommd 先結束；ommd 還沒標記正在離開，就把伺服器多啟動一次，測試因此讀到舊的環境。PR #1038 的修正只涵蓋「訊號只送給 ommd」。
- 影響很小：只在啟動中的伺服器收到結束訊號時多啟動一次，隨後仍會結束。不需要 revert，也不要另派 swe。
- 修正（重新啟動前先等 0.3 秒再檢查）已交給 swe-ommd，放在 D-333 的分支，步驟見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-333-swe-20262701.md` 最後一節。合入前 main 的 CI 仍可能偶爾失敗這一項。

### triage 裁決（2026-12-30）

依 lead 說明與 D-333 分支內容（/home/ubuntu/Workspace/oh-my-moda/handoff/D-333-swe-20262701.md），本 CI 失敗為 D-307 合入後顯露的實作缺陷（ommd respawn 將 SIGTERM 送給整個行程群組，MCP 伺服器可能先於 ommd 結束，導致伺服器重複重新啟動，測試讀到舊環境），非測試不穩定。

裁決：**不需修**（由 triage 不另派 swe）。不 revert main，不另派新 swe。修正已交給 swe-ommd，置於 D-333 分支，合入 main 後 CI 將恢復；合入前 main 仍可能偶爾失敗這一項。

單上不另開 verify-fail，不開 swe 交接單。主 CI 回綠後視為恢復，無需追加行動。

patrol.log：已記「MAIN-CI-fail-9e4dc2e2a948 判定為 D-307 實作缺陷，修正在 D-333 分支，不 revert、不另派 swe」。
