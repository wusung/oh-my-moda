//! 本 crate 的整合測試只編成這一個執行檔。會改變環境變數、目前目錄或全域狀態的測試用 `isolated!()`。
//! 每個 mod 宣告對應 tests/it/ 下的一個測試檔，依字母序排列。

mod auto_mode_settings;
mod d015_add_dir;
mod d058_permission_mode_names;
mod d067_read_scope_exempt;
mod d095_tool_exempt;
mod d100_managed_model;
mod d117_project_permission_mode;
mod d144_glob_rules;
mod d172_decision;
mod d172_readonly_fuzz;
mod d172_support;
mod d194_nesting_stack;
mod d219_rule_tables;
mod d220_real_bash;
mod d220_rule_tables;
mod d280_command_guard;
mod isolated;
mod permission_gate;
mod sa181_api_key_helper;
mod sa307_permission_mode_values;
mod sa333_git_fuzz;
mod sa355_local_rules;
