# SA-007 Release

- **Task ID**: SA-007（Skills 實作，依 REQ-007-skills.md）
- **main hash**: 42cd95f（ff-only merge，前一個 main 為 ffecd9b）
- **分支**: SA-007-swe-52（已 merge 並刪除）
- **變更摘要**：
  - 新增 `crates/oh-my-omda-agent/src/skills.rs`：SKILL.md 解析、name 校驗、路徑穿越防護、腳本沙盒執行（env_clear 最小環境、cwd=skill dir、牆鐘逾時、逾時 kill）、prompt-only skill 支援、逾時可由 frontmatter `timeout_secs` 設定（預設 30、上限 300）
  - `/skill <name> [args...]` 執行 skill；新增 `/skill available` 列出已安裝 skills（AC-007-04）
  - 修復 `Agent::handle_slash_command` 每次重建 SkillManager 導致 loaded 狀態遺失
  - `--interactive` 改走 `interactive_loop()`（原 echo 雛形不處理任何指令）
  - 移除 `Skill::load_from_dir` stub、`ToolFactory`、slash_commands 內 ExampleTool
  - 文件：`docs/skills.md`；測試：8 個單元測試 + 6 個整合測試（`tests/skills_test.rs`）
- **文件**：
  - 測試報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/test-reports/SA-007.md`
  - QA 自審：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/qa/SA-007.md`
- **驗證**：rebase 後 `cargo build --workspace` 乾淨；`cargo test --workspace` 全綠（0 failed, 1 個既有 ignored）
- **請 platform 執行**：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-omd.sh SA-007`，完成後回報 `DEPLOY PASS/FAIL <hash>`
