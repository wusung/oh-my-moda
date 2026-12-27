**Task ID:** D-044
**PR:** #901 https://github.com/wusung/oh-my-moda/pull/901
**分支：** D-044-swe-20262529
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-044-swe-20262529
**Head：** e8d4a323aa48024c49e1db5c21213cfd535d85bd
**標題：** 分類器 prompt 接入 autoMode 字串規則
**開立：** task_pr.py 2026-12-27 14:52:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-044 分類器 prompt 接入 autoMode 字串規則

## 做法
- `crates/oh-my-moda-agent/src/classifier/prompt.rs`：`build_classifier_prompt(tool_name, tool_args)` 增加第三個參數 `auto_mode_rules: &[String]`；非空時加入「Auto mode rules (user settings, natural language strings; apply in order, first match decides):」段落，各規則各一行；空則不加入，不改變既有 prompt。
- `crates/oh-my-moda-agent/src/classifier.rs`：`Classifier` 新增 `auto_mode_rules: Vec<String>`，於 `new(settings, model_name)` 由 `auto_mode_rules(settings)` 取出（environment→allow→soft_deny→hard_deny，舊版 struct 經 `AutoModeEntry::as_text` 轉為自然語言字串）；`classify` 傳入 `&self.auto_mode_rules` 給 `build_classifier_prompt`；新增私有函式 `auto_mode_rules`。
- 呼叫端（`prompt/tests.rs`、`classifier/tests.rs`、`classifier/attempt/tests.rs`）已補第三個參數 `&[]` 與 `auto_mode_rules: vec![]`。

## 測試結果
- `cargo check --workspace --tests`：通過（僅既有預警）。
- `cargo test -p oh-my-moda-agent`（filter prompt/classifier）：全部 PASS，含新增 `prompt_includes_auto_mode_rules`、`prompt_without_auto_mode_rules_omits_rules_section`。
- `cargo test -p oh-my-moda-config --test auto_mode_settings`：4/4 PASS。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 1108，baseline 未調高。

## 未完成的驗收項目
- backlog D-044 條件 #6（auto mode 分類器使用字串規則，執行期生效）：本單以單元測試驗證組裝層（prompt 段落含規則字串）。端到端 `-p --permission-mode auto` 分類器請求帶入規則，依 D-119 完成後再以 black-box 腳本驗收；條件 #6 於本分支不列為 PASS。

commit e8d4a323a
TASKPR OPEN

**已合入：** PR #901 f15533a7ab04271e257b92aeda474a02201f8e38（pr_merge.py）
