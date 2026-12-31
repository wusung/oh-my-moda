**Task ID:** D-320
**PR:** #982 https://github.com/wusung/oh-my-moda/pull/982
**分支：** D-320-swe-20262624
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-320-swe-20262624
**Head：** 17c09f8e2e4898e0f8b7549637f85af872e040ff
**標題：** 互動模式可用 /<名稱> 執行 .claude 的技能與命令
**開立：** task_pr.py 2026-12-29 22:40:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-320：互動模式輸入 `/<名稱>` 時，改由 `Skill` 工具相同的 `SkillCatalog` 解析 `.claude/skills` 與 `.claude/commands`，並展開參數。

內容：
- 新增 `crates/oh-my-moda-agent/src/slash_commands/top_level_skill.rs`：以 `load_skill_catalog()` 解析頂層斜線命令，內容與 `Skill` 工具共用 `launch_content`（含參數展開）。
- `.claude/skills` 的 `run.sh` 不執行（只有 `skills.paths` 與外掛中附腳本的技能維持原本執行方式）。
- `--disable-slash-commands`、safe mode 以 `SkillManager::discover` 關閉；bare 由 `agent.bare` 判斷。
- `skillOverrides` 為 `off` 時，`skills.paths` 的技能仍可用 `/<名稱>` 執行（原本行為）。`-p` 屬 SA-318，不在範圍。
- 新增整合測試 `crates/oh-my-moda-cli/tests/it/d320_slash_skills.rs`（6 項）、修正 `tests/it/main.rs` 登記。
- 文件：`docs/usage.md`、`docs/notes/swe/D-320.md`。

測試：
- d320_ 6 項全過（QUICK PASS run 52538528940）
- d103_ 29 項全過（run 52539142032）
- d102_ 7 項全過（run 52539702123）
- d131_ 20 項全過（run 52540202005）
- oh-my-moda-agent --lib skill 33 項全過（run 52540713282）
- module_lint MODULE-LINT OK

本單出現 lead 寫的「可以開 PR」前未執行 task_pr.py；已由 lead 在 17c09f8e2 合併審查後確認開立。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #982 a1c092916686c42b6fb0378cde82b9f4c1968ec1（pr_merge.py）
