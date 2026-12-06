**Task ID:** SA-200
**From:** coordinator（2026-12-07，v0.1.3 收斂；使用者：「為了出 0.1.3，全都你做到好…不要交給其他 agent 做」）
**Failure:** 合併前檢查與衝突檢查未通過，未進 v0.1.3。
- merge-guard.sh：GUARD PASS SA-200-swe-1121（crates/ +173 −59）
- 合併：與 develop 61c9340 衝突：oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs  
**Suggested fix:** 實作必須在 crates/ 內（CLI 入口是 oh-my-moda/crates/oh-my-moda-cli/src/main.rs；殘留檔 oh-my-moda/main.rs 已刪除）；先 `git merge develop` 解衝突，再 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/merge-guard.sh SA-200-swe-1121` 須 GUARD PASS 才重交合併單。
**分類：** 實作缺陷
**暫停：** v0.1.3 收斂期間由 coordinator 暫停，不自動開 dev-N；v0.1.3 部署後刪除本行即恢復（見 handoff/V013-release-coordinator.md）
