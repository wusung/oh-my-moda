#!/usr/bin/env bash
# 驗收腳本 SA-095（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-075-output-style.md；部署 ommd @ ea688b711；qa 實測 2026-12-20）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# SA-095 Output style：/output-style [style]、自訂風格、frontmatter、settings outputStyle、權限不變、keep-coding-instructions。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }

echo "=== SA-095 Output style（REQ-075；bin=$BINP 沙盒=$SB）==="

# AC-075-01：/output-style concise 後下一則回應 ≤3 句且無前言；outputStyle 已寫入 .claude/settings.local.json。
skip 1 "AC-075-01：/output-style concise 需互動 slash 並讀取模型下一則回應，ommd 非 TTY 不接受互動輸入（script 被防護攔截），未黑箱；原始碼證據：crates/oh-my-moda-agent/src/slash_commands.rs handle_output_style（寫 .claude/settings.local.json outputStyle）、crates/oh-my-moda-config/src/output_style.rs builtin_content(Concise) 為 1-3 句無前言"
# AC-075-02：outputStyle 小寫拼錯退回 Default；/output-style Explanatory 指令路徑正確切換（指令不分大小寫，設定值大小寫敏感）。
skip 2 "AC-075-02：需互動 slash 切換並驗證下一則行為，未黑箱；原始碼證據：crates/oh-my-moda-config/src/output_style.rs find_exact（大小寫敏感）/ find（不分大小寫）、selected() 未知退回 Default；crates/oh-my-moda-config/src/output_style/tests.rs selected_is_case_sensitive"
# AC-075-03：建立 .claude/output-styles/terse.md（name: Terse），重啟後列表出現 Terse；巢狀子目錄以最近者為準。
skip 3 "AC-075-03：需建立目錄佈局並重啟 session，未黑箱；原始碼證據：crates/oh-my-moda-config/src/output_style.rs load_project_nested（最近者覆蓋）、load_dir（遞迴 *.md）、OutputStyleSet::list"
# AC-075-04：frontmatter 含未知欄位仍載入；YAML 語法錯誤以檔名載入且不中斷。
skip 4 "AC-075-04：需建立異常 frontmatter 檔並重啟，未黑箱；原始碼證據：crates/oh-my-moda-config/src/output_style.rs parse_style_file（未知欄位靜默忽略；YAML 解析失敗以檔名載入、欄位全空、不中斷）；crates/oh-my-moda-config/src/output_style/tests.rs parse_style_file_unknown_fields_ignored / bad_yaml_falls_back_to_filename"
# AC-075-05：切換到 Explanatory 後，工具呼叫權限提示行為與切換前一致（output style 不改變權限）。
skip 5 "AC-075-05：需互動權限提示比較，未黑箱；原始碼證據：REQ-075 NFR-075-01（切換風格不得變更權限模式）、output_style.rs 僅處理回應指令不碰 permission rules"
# AC-075-06：keep-coding-instructions: false 不含內建 SWE 指令；true 保留。
skip 6 "AC-075-06：需檢視 full system prompt 是否含內建 SWE 指令，未黑箱；原始碼證據：crates/oh-my-moda-config/src/output_style.rs OutputStyle.keep_coding_instructions、agent.rs 套用風格至系統提示"

echo "=== 結束（fail=$fail）==="
exit $fail
