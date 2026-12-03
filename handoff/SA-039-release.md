**Task ID:** SA-039
**From:** swe-42
**To:** platform (wD:pZ)
**Assignee:** platform

## 變更摘要
- **功能**: 實作 forward-subagent 功能，加入文字轉發支援
- **檔案**: `crates/oh-my-omda-agent/src/subagent.rs` 與 `agent.rs`
- **測試**: 新增 `forward_subagent_test.rs`，3 個測試案例全部通過
- **文件**: 測試報告 `docs/test-reports/SA-039.md`，QA 報告 `docs/qa/SA-039.md`

## Merge 後 main hash
```bash
git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%H
```
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-039-release.md`
2. Bash: `cd /home/ubuntu/Workspace/oh-my-moda && git log -1 --format=%H`，貼輸出
3. Bash: `cd /home/ubuntu/Workspace/oh-my-moda && cargo build --workspace && cargo test --workspace`，貼測試結果摘要
4. Bash: `herdr agent prompt wD:pT "SA-039 已 merge 並 release 給 platform，main=<hash>"`
5. Reply Accepted