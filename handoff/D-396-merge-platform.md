**Task ID:** D-396
**PR:** #1235 https://github.com/wusung/oh-my-moda/pull/1235
**分支：** D-396-swe-20263069
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-396-swe-20263069
**Head：** 8fd71032d2a27dd13c82172eaef26cba2af5d220
**標題：** D-396: 不同外掛的同名技能都可用
**開立：** task_pr.py 2027-01-02 13:28:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

不同外掛有同名技能時，兩個 `<外掛>:名稱` 都要能用（REQ-291 AC-291-16b、REQ-311 FR-311-03）。

## 本次修正與原因

PR #1235 首次提交以 `<外掛>:<技能>` 作為 `skill_manager.loaded_skills` 鍵並以限定名去重，導致 CI 回歸失敗：
`d131_plugin_skill_command::directory_name_and_reload_still_work`、`session_plugins::tests::{already_loaded_skill_wins_over_registry,enabled_plugin_is_loaded_and_disabled_is_not,missing_dir_and_missing_path_only_warn}` 與 `sa348_load_hooks` 的裸名先贏／去重警告行為壞掉。

修正為：
- `loaded_skills` 以裸名為鍵，先登記者擁有（`/skill remove <裸名>`、`list_loaded_skills()` 裸名行為回復）；
- `register_plugin_skill` 同名時保留第一份定義、不失敗；
- 去重僅對明確指定載入的外掛（`--plugin-dir`/`--plugin-url`）生效，已安裝外掛（registry）彼此不去重，讓不同外掛的同名技能於目錄層以 `<外掛>:<技能>` 並存，Skill 工具以全名載入、裸名回報歧義。

## 驗收條件（REQ-291 AC-291-16b、REQ-311 FR-311-03）

- 外掛 `alpha`、`beta` 各有技能 `dup`：目錄列兩筆 `alpha:dup`、`beta:dup`；`Skill("alpha:dup")` / `Skill("beta:dup")` 各載入自己的內容；`Skill("dup")` 回 `Unknown skill: dup. Several skills match that name: alpha:dup, beta:dup — invoke one by its full name.`；裸名 `/dup` 指向 `--plugin-dir` 順序在前者。
- 明確載入的外掛同名技能勝出，registry 中同名技能被略過並警告一次，其餘技能照常載入。

## 驗證

- `quick_test.py check oh-my-moda-agent` / `oh-my-moda-cli`：QUICK PASS local（cargo check --tests 編譯通過，module_lint 未變更規模邊界）
- `quick_test.py test oh-my-moda-agent d131_`：QUICK PASS（20 passed；含 `directory_name_and_reload_still_work`）
- `session_plugins` bin 單元測試（腳本無 lib target，本機 `cargo test -p oh-my-moda-cli --bin ommd session_plugins`）：4 passed（含 `already_loaded_skill_wins_over_registry`、`enabled_plugin_is_loaded_and_disabled_is_not`、`missing_dir_and_missing_path_only_warn`）
- `quick_test.py test oh-my-moda-cli sa348_load_hooks`：QUICK PASS（9 passed；含 L4 裸名先贏警告）
- `quick_test.py test oh-my-moda-cli d396_dup_skill`：QUICK PASS（2 passed；AC-291-16b 兩項驗收）

## 變更

- `oh-my-moda/crates/oh-my-moda-agent/src/plugin/loading.rs`：`load_plugin_inner` 去重以「明確載入者（registered == None）的裸名」為 taken，已安裝外掛彼此不去重。
- `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs`：`register_plugin_skill` 以裸名為 `loaded_skills` 鍵，同名保留第一份定義。
- `docs/notes/swe/D-396.md`：新增 `## 2027-01-02 swe-20263078` 筆記（結果／根因／教訓）。

## 提交（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-396-swe-20263069 log --oneline main..HEAD`）

8fd71032d2 D-396: 裸名鍵先贏，明確載入者優先，registry 外掛彼此並存（REQ-291 AC-291-16b）
6fca05dd72 D-396: skill_manager 回復裸名鍵，跨外掛同名技能於目錄層並存（REQ-291 AC-291-16b）
b182efbfd5 D-396: 不同外掛的同名技能都可用（REQ-291 AC-291-16b）

分支：D-396-swe-20263069；worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-396-swe-20263069。
不合併、不移除 worktree、不直接執行 gh，推進器之後會關本 tab。
