**Task ID:** SA-046
**From:** swe-62
**To:** platform
**Type:** Release

## 摘要

`omd` agent 結束時自動將當輪對話中 `"summary"` 欄位的關鍵決策寫入 project memory
（`/home/ubuntu/.claude/projects/-home-ubuntu-Workspace-oh-my-moda/memory/<slug>.md`，frontmatter `type: project`），並維護 `MEMORY.md` 索引；同名記憶更新不重複；無 summary 不寫入；失敗不影響 run；`OMD_MEMORY_DIR` 可覆寫目錄（測試用）。

## main hash

f8af499（`SA-046: auto-capture key decisions into project memory at agent run end`，ff-only merge，基底 0260fa7 含 SA-045 @ d17438a）

## 變更檔案

- oh-my-omda/crates/oh-my-omda-agent/src/tool/memory.rs（新增 MemoryTool）
- oh-my-omda/crates/oh-my-omda-agent/src/tool/mod.rs（註冊 memory 模組）
- oh-my-omda/crates/oh-my-omda-agent/src/agent.rs（run 結束時自動呼叫 MemoryTool）
- oh-my-omda/crates/oh-my-omda-agent/tests/memory_tool_test.rs（3 項測試）
- oh-my-omda/examples/memory/example_memory.md（格式範例）
- docs/changelog.md、docs/test-reports/SA-046.md、docs/qa/SA-046.md

## 測試／QA 報告

- 測試：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-046.md（cargo test --workspace 82 passed / 0 failed；clippy 對本次檔案 0 警告）
- QA 自審：/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-046.md（AC-1～AC-5 全數通過；Step 6 無 shutdown hook，以 Agent::run 結尾等價實作，已註明偏差）

## 部署指示

```
bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-046
```
