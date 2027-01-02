**Task ID:** D-396
**PR:** #1235 https://github.com/wusung/oh-my-moda/pull/1235
**分支：** D-396-swe-20263069
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-396-swe-20263069
**Head：** b182efbfd53767e85129c7445609aa87fe25309c
**標題：** D-396: 不同外掛的同名技能都可用
**開立：** task_pr.py 2027-01-02 11:53:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

不同外掛有同名技能時，兩個 `<外掛>:名稱` 都要能用（REQ-291 AC-291-16b、REQ-311 FR-311-03）。

## 變更

- `crates/oh-my-moda-agent/src/plugin/loading.rs`：`load_plugin_inner` 的重複名檢查改為以 `<外掛>:<技能>` 限定名比較，跨外掛同名技能不再被略過（僅同一外掛內重複名仍由 `discover_loadable` 略過）。
- `crates/oh-my-moda-agent/src/slash_commands.rs`：`register_plugin_skill(definition, plugin_name)` 以 `<外掛>:<技能>` 為 `loaded_skills` 鍵，讓不同外掛同名技能並存；裸名由最先載入者擁有。
- `crates/oh-my-moda-agent/src/skill_catalog/mod.rs`：新增 `SkillCatalog::ambiguous_plugin_names`。
- `crates/oh-my-moda-agent/src/tool/skill.rs`：`Skill` 工具給裸名且對應多個外掛技能時，回 `Unknown skill: <名>. Several skills match that name: <a:名>, <b:名> — invoke one by its full name.`；`<外掛>:<技能>` 各自載入。
- `crates/oh-my-moda-cli/tests/it/d396_dup_skill.rs`（新）：AC-291-16b 測試；`tests/it/main.rs` 依字母序註冊。

## 驗證

- `module_lint.py`：MODULE-LINT OK
- `quick_test.py test oh-my-moda-cli d396_`：QUICK PASS（2 passed）
- `quick_test.py test oh-my-moda-agent --lib`：QUICK PASS（1759 passed）
- `quick_test.py test oh-my-moda-cli --lib`：QUICK PASS

## 行為

- 外掛 `alpha`、`beta` 各有技能 `dup` → 清單兩筆 `alpha:dup`、`beta:dup`；`Skill("alpha:dup")` / `Skill("beta:dup")` 各載入自己的內容。
- `Skill("dup")` → 歧義錯誤，列出 `alpha:dup, beta:dup`，提示以全名呼叫。
- `/dup` → 載入 `--plugin-dir`（已安裝外掛登記順序）在前者。

不合併、不移除 worktree、不直接執行 gh。
