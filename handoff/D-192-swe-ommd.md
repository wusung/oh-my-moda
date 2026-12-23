# D-192 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-192（defect，Medium）：`autoMode` 規則支援 `$defaults`，各來源改為串接，managed 不再整段取代（REQ-067 FR-067-09～11）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-192-swe-ommd`（分支 `D-192-swe-ommd`，已建好）。

## 需求
- 四個類別各自依「使用者層、`--settings`、managed」串接，不去重。
- 元素恰為 `$defaults` 時，在第一次出現的位置換成該類別的內建規則，其餘的 `$defaults` 移除。
- 沒有 `$defaults` 且串接結果不是空的：只用自訂規則。串接結果是空的：用內建規則。
- `config` 與 `critique` 共用同一份結果。`critique` 標明自訂規則是「加入」還是「取代」內建規則；沒有自訂規則時不送請求。
- **這次不做：** `reset`（FR-067-12）與專案層排除（D-191）。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔先 Read 再 Edit，新檔用 Write；路徑一律用絕對路徑。
- Edit 的 `old_string` 只放要改的行，不要刪掉相鄰的 `use` 或註解。程式碼照下文逐字抄，引號前不要加反斜線。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列檔案。

`W` 代表 `/home/ubuntu/Workspace/oh-my-moda-wt/D-192-swe-ommd`，`C` 代表 `W/oh-my-moda/crates`，執行時請換成完整路徑。

## 步驟 1：新檔 `C/oh-my-moda-config/src/auto_mode/resolve.rs`
```rust
//! D-192（REQ-067 FR-067-09～11）：`autoMode` 各來源的串接與 `$defaults` 展開。
//! `auto-mode config`、`auto-mode critique` 與分類器共用，讀取處不自行合併。
use super::{default_auto_mode_settings, AutoModeEntry, AutoModeSettings, CATEGORIES};

/// 代表該類別全部內建規則的元素；須完全相同（區分大小寫、不去空白）。
const DEFAULTS_MARKER: &str = "$defaults";

/// 一個類別的自訂規則，供 `critique` 使用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomRules {
    pub category: &'static str,
    /// 自訂規則，不含 `$defaults`。
    pub custom: Vec<String>,
    pub builtin: Vec<String>,
    /// true：自訂規則加入內建規則；false：取代。
    pub keeps_builtin: bool,
}

fn is_marker(entry: &AutoModeEntry) -> bool {
    matches!(entry, AutoModeEntry::Text(s) if s == DEFAULTS_MARKER)
}

fn expand(rules: &[AutoModeEntry], builtin: &[AutoModeEntry]) -> Vec<AutoModeEntry> {
    if rules.is_empty() {
        return builtin.to_vec();
    }
    let mut out = Vec::new();
    let mut expanded = false;
    for rule in rules {
        if !is_marker(rule) {
            out.push(rule.clone());
        } else if !expanded {
            out.extend_from_slice(builtin);
            expanded = true;
        }
    }
    out
}

impl AutoModeSettings {
    /// 把較高優先層的規則接在後面；不去重，也不取代。
    pub(crate) fn append(&mut self, higher: &Self) {
        for key in CATEGORIES {
            let more = higher.category(key);
            if !more.is_empty() {
                let slot = self.category_mut(key).expect("CATEGORIES 皆有對應欄位");
                slot.get_or_insert_with(Vec::new).extend_from_slice(more);
            }
        }
    }

    /// 生效規則：展開 `$defaults`；沒有規則的類別用內建規則。
    pub fn effective(&self) -> Self {
        let builtin = default_auto_mode_settings();
        let mut out = Self::default();
        for key in CATEGORIES {
            let rules = expand(self.category(key), builtin.category(key));
            *out.category_mut(key).expect("CATEGORIES 皆有對應欄位") = Some(rules);
        }
        out
    }

    /// 有自訂規則的類別；只有 `[]` 或 `$defaults` 的類別不列。
    pub fn custom_rules(&self) -> Vec<CustomRules> {
        let builtin = default_auto_mode_settings();
        let texts = |rules: &[AutoModeEntry]| -> Vec<String> {
            rules.iter().filter(|r| !is_marker(r)).map(AutoModeEntry::as_text).collect()
        };
        CATEGORIES
            .into_iter()
            .map(|category| CustomRules {
                category,
                custom: texts(self.category(category)),
                builtin: texts(builtin.category(category)),
                keeps_builtin: self.category(category).iter().any(is_marker),
            })
            .filter(|rules| !rules.custom.is_empty())
            .collect()
    }
}
```

## 步驟 2：`C/oh-my-moda-config/src/auto_mode.rs`（2 處）
1. `pub use entry::{AutoModeEntry, AutoModeRule};` 的下一行加：
```rust
mod resolve;
pub use resolve::CustomRules;
```
2. 在 `    /// 依鍵名取分類的可變參照。` 這一行之前加：
```rust
    /// 依鍵名取分類的規則；沒設定時為空。
    pub fn category(&self, key: &str) -> &[AutoModeEntry] {
        let slot = match key {
            "environment" => &self.environment,
            "allow" => &self.allow,
            "soft_deny" => &self.soft_deny,
            "hard_deny" => &self.hard_deny,
            _ => return &[],
        };
        slot.as_deref().unwrap_or_default()
    }

```

## 步驟 3：`C/oh-my-moda-config/src/settings/layer_merge.rs`（5 處）
1. `overlay_managed` 內的 `overlay! {` 清單，刪掉 `        auto_mode: "autoMode",` 這一行（其他行不動）。
2. `    overlay_gate(&mut base.disable_auto_mode, &managed.disable_auto_mode);`（縮排 4 格、參數是 `&managed.` 的那一行）的上一行加：
```rust
    base.auto_mode.append(&managed.auto_mode); // D-192：串接，不取代
```
3. `merge_candidates` 內，`    let mut fail_src: Option<String> = None;` 的下一行加：
```rust
    let mut auto_mode = super::AutoModeSettings::default();
```
4. `merge_candidates` 內，`        super::http_hook::drop_null_limits(&mut obj); // D-203` 的下一行加：
```rust
        obj.remove("autoMode"); // D-192：不經 deep_merge，避免去重
        auto_mode.append(&parsed.settings.auto_mode);
```
5. `merge_candidates` 內，`        parsed.settings.model_origins = origins;` 的下一行加：
```rust
        parsed.settings.auto_mode = auto_mode;
```

## 步驟 4：CLI（`C/oh-my-moda-cli/src/commands/auto_mode/`）
1. `config.rs`：`use` 兩行換成一行 `use oh_my_moda_config::settings::Settings;`；`run` 內從 `let defaults = ...` 到 `let json = ...` 四行換成：
```rust
    let json = serde_json::to_string_pretty(&Settings::load()?.auto_mode.effective())?;
```
   `/// 使用者設定有覆寫的類別以使用者值為準，未設定的類別以內建預設填充。` 換成 `/// 各來源的規則串接後展開 `$defaults`；沒有規則的類別用內建規則（REQ-067 FR-067-09）。`
2. `mod.rs`：刪掉整個 `effective` 函式與它上方的一行 `///` 註解。`filter_by_label` 不動。
3. `tests.rs`：`use super::{effective, filter_by_label};` 換成 `use super::filter_by_label;`；三處 `effective(&user, &defaults)` 都換成 `user.effective()`。其他不動。
4. `critique.rs`：
   - 刪掉 `use crate::commands::auto_mode::effective;`；`use oh_my_moda_config::settings::{default_auto_mode_settings, AutoModeSettings, Settings};` 換成兩行：
```rust
use oh_my_moda_config::auto_mode::CustomRules;
use oh_my_moda_config::settings::Settings;
```
   - `run` 內，從 `    let defaults = default_auto_mode_settings();` 到 `if !has_custom { ... }` 的右大括號，整段換成：
```rust
    let settings = Settings::load()?;
    let custom = settings.auto_mode.custom_rules();
    if custom.is_empty() {
        println!("沒有自訂的 autoMode 規則，無需評估。");
        return Ok(());
    }
```
   - `build_critique_prompt(&effective)` 換成 `build_critique_prompt(&custom)`。
   - `build_critique_prompt` 整個函式換成：
```rust
/// 逐類別列出自訂規則、內建規則與兩者的關係（FR-067-11）。
fn build_critique_prompt(rules: &[CustomRules]) -> String {
    let categories: Vec<serde_json::Value> = rules
        .iter()
        .map(|r| {
            let relation = if r.keeps_builtin { "加入內建規則" } else { "取代內建規則" };
            serde_json::json!({
                "category": r.category,
                "relation": relation,
                "custom": r.custom,
                "builtin": r.builtin,
            })
        })
        .collect();
    let mut s = String::new();
    s.push_str("請評估以下 auto mode 權限規則設定，並提供改進建議：\n\n");
    s.push_str("```json\n");
    s.push_str(&serde_json::to_string_pretty(&categories).unwrap_or_default());
    s.push_str("\n```\n\n");
    s.push_str("規則分為四類：environment、allow、soft_deny、hard_deny；只列出有自訂規則的類別。\n");
    s.push_str("custom 是自訂規則，builtin 是內建規則，relation 說明兩者的關係。\n");
    s.push_str("請從安全性、誤判風險、與操作性角度給出具體改進建議。");
    s
}
```

## 步驟 5：新檔 `C/oh-my-moda-cli/tests/d192_auto_mode_merge.rs`
```rust
//! D-192（REQ-067 AC-067-11、12、15）：`autoMode` 的 `$defaults` 展開與各來源串接。
#![cfg(unix)]

mod d151_support;

use d151_support::{Model, Run, Sandbox};
use oh_my_moda_config::settings::default_auto_mode_settings;
use serde_json::{json, Value};

const CATEGORIES: [&str; 4] = ["environment", "allow", "soft_deny", "hard_deny"];

fn builtin(category: &str) -> Vec<Value> {
    let all = serde_json::to_value(default_auto_mode_settings()).unwrap();
    all[category].as_array().unwrap().clone()
}

/// `parts` 中的 `內建` 換成該類別的內建規則。
fn expected(category: &str, parts: &[&str]) -> Value {
    let mut out = Vec::new();
    for part in parts {
        if *part == "內建" {
            out.extend(builtin(category));
        } else {
            out.push(json!(part));
        }
    }
    Value::Array(out)
}

fn layer(category: &str, rules: Value) -> Value {
    json!({"autoMode": {category: rules}})
}

fn config(sb: &Sandbox) -> Value {
    let run = sb.run(&["auto-mode", "config"]);
    assert!(run.ok, "{}", run.all());
    serde_json::from_str(&run.stdout).unwrap()
}

/// 使用者層、`OMMD_SETTINGS_FILE`、managed 的 `allow`；`null` 表示沒設。
fn allow(user: Value, custom: Value, managed: Value) -> Value {
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", user));
    sb.write("custom.json", &layer("allow", custom));
    sb.write("managed.json", &layer("allow", managed));
    let path = sb.path("custom.json").display().to_string();
    sb.set("OMMD_SETTINGS_FILE", &path);
    config(&sb)["allow"].clone()
}

#[test]
fn every_category_expands_in_place_and_ignores_empty_arrays() {
    for category in CATEGORIES {
        let sb = Sandbox::new();
        sb.write("home/.ommd/settings.json", &layer(category, json!(["A", "$defaults", "B"])));
        assert_eq!(config(&sb)[category], expected(category, &["A", "內建", "B"]), "D1 {category}");
        sb.write("home/.ommd/settings.json", &layer(category, json!([])));
        assert_eq!(config(&sb)[category], expected(category, &["內建"]), "D4 {category}");
    }
}

#[test]
fn single_layer_rules() {
    let same = builtin("allow")[0].as_str().unwrap().to_string();
    let odd = [" $defaults", "$DEFAULTS", "$defaults ", "${defaults}", ""];
    let cases: [(&str, Value, Vec<&str>); 5] = [
        ("D2", json!(["$defaults", "A", "$defaults"]), vec!["內建", "A"]),
        ("D3", json!(["A"]), vec!["A"]),
        ("D5", json!(["A", "B", "A"]), vec!["A", "B", "A"]),
        ("D6", json!(["$defaults", same.as_str()]), vec!["內建", same.as_str()]),
        ("D7", json!(odd), odd.to_vec()),
    ];
    for (name, user, want) in cases {
        assert_eq!(allow(user, Value::Null, Value::Null), expected("allow", &want), "{name}");
    }
}

#[test]
fn layers_are_concatenated_in_order() {
    let none = Value::Null;
    let cases: [(&str, [Value; 3], &[&str]); 9] = [
        ("D8", [json!(["U1", "X"]), json!(["F1", "X"]), json!(["M1", "X"])], &["U1", "X", "F1", "X", "M1", "X"]),
        ("D9", [json!(["$defaults", "U1"]), json!(["F1"]), none.clone()], &["內建", "U1", "F1"]),
        ("D10", [json!(["U1"]), json!(["F1", "$defaults"]), none.clone()], &["U1", "F1", "內建"]),
        ("D11a", [json!(["U1"]), none.clone(), json!(["M1", "$defaults"])], &["U1", "M1", "內建"]),
        ("D11b", [json!(["$defaults", "U1"]), none.clone(), json!(["M1"])], &["內建", "U1", "M1"]),
        (
            "D12",
            [json!(["$defaults", "U1"]), json!(["$defaults", "F1"]), json!(["$defaults", "M1"])],
            &["內建", "U1", "F1", "M1"],
        ),
        ("D13a", [json!([]), json!(["F1"]), none.clone()], &["F1"]),
        ("D13b", [json!(["U1"]), none.clone(), json!([])], &["U1"]),
        ("D13c", [none.clone(), none, json!([])], &["內建"]),
    ];
    for (name, [user, custom, managed], want) in cases {
        assert_eq!(allow(user, custom, managed), expected("allow", want), "{name}");
    }
}

#[test]
fn categories_and_user_files_are_independent() {
    let mut sb = Sandbox::new();
    sb.write("home/.claude/settings.json", &layer("allow", json!(["C1"])));
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["O1"])));
    sb.write("custom.json", &layer("soft_deny", json!(["F1"])));
    sb.write("managed.json", &layer("hard_deny", json!(["M1"])));
    let path = sb.path("custom.json").display().to_string();
    sb.set("OMMD_SETTINGS_FILE", &path);
    let all = config(&sb);
    assert_eq!(all["allow"], json!(["C1", "O1"]));
    assert_eq!(all["soft_deny"], json!(["F1"]));
    assert_eq!(all["hard_deny"], json!(["M1"]));
    assert_eq!(all["environment"], expected("environment", &["內建"]));
}

/// 執行 `critique`；回傳結果與模型收到的全部請求。
fn critique(user: Value, managed: Value) -> (Run, String) {
    let model = Model::start(&[]);
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", user));
    sb.write("managed.json", &layer("allow", managed));
    sb.set("OMMD_BASE_URL", &format!("http://127.0.0.1:{}", model.port));
    sb.set("OMMD_AUTH_TOKEN", "test-model-token");
    let run = sb.run(&["auto-mode", "critique"]);
    assert!(run.ok, "{}", run.all());
    let seen = model.seen.lock().unwrap().join("\n");
    (run, seen)
}

#[test]
fn critique_says_whether_custom_rules_add_or_replace() {
    let first = builtin("allow")[0].as_str().unwrap().to_string();
    let (_, seen) = critique(json!(["$defaults", "RULE-A"]), Value::Null);
    assert!(seen.contains("RULE-A") && seen.contains(&first) && seen.contains("加入內建規則"), "{seen}");
    assert!(!seen.contains("取代內建規則") && !seen.contains("$defaults"), "{seen}");
    let (_, seen) = critique(Value::Null, json!(["RULE-M"]));
    assert!(seen.contains("RULE-M") && seen.contains("取代內建規則"), "{seen}");
    assert!(!seen.contains("加入內建規則"), "{seen}");
}

#[test]
fn critique_without_custom_rules_sends_nothing() {
    for user in [json!([]), json!(["$defaults"])] {
        let (run, seen) = critique(user, Value::Null);
        assert!(run.stdout.contains("沒有自訂的 autoMode 規則"), "{}", run.all());
        assert_eq!(seen, "");
    }
}
```

## 步驟 6：`W/docs/usage.md`（3 處）
1. 以 `- `ommd auto-mode config`：印出合併後的規則 JSON` 開頭的那一行，把「使用者設定有覆寫的類別以使用者值為準，未設定的類別以內建預設填充；」換成「各來源的規則會串接並展開 `$defaults`（見 D-044 一節）；」。
2. 以 `- `ommd auto-mode critique [--model <模型>]`：` 開頭的那一行，把「使用者設定沒有任何 autoMode 規則時只印「無需評估」並結束。」換成「請求會標明自訂規則是加入還是取代內建規則；沒有自訂規則時只印「無需評估」並結束。」。
3. `- `ommd auto-mode config` 列出合併後的字串規則。` 這一行的下一行加：
```markdown
- v0.11.0 起（D-192），各來源的規則依使用者層、`--settings`（`OMMD_SETTINGS_FILE`）、managed 的順序串接，不去重；managed 不再整段取代使用者的規則。
- 某分類設了規則而沒有寫 `"$defaults"` 時，該分類的內建規則全部不採用。要保留內建規則，請在陣列中加入 `"$defaults"`，例如 `"soft_deny": ["$defaults", "Never push to main"]`；內建規則會放在第一個 `"$defaults"` 的位置。空陣列等同沒設。
```

## 步驟 7：自查與提交
1. Bash，貼原始輸出：
   - `git -C W status --short`（應為 7 個 M、2 個 ??）
   - `git -C W diff`
   - `grep -rn 'auto_mode::effective\|effective(&user' C/oh-my-moda-cli/src/commands/auto_mode`（應沒有輸出）
   - `grep -c 'auto_mode' C/oh-my-moda-config/src/settings/layer_merge.rs`
2. Bash：`git -C W add oh-my-moda/crates docs/usage.md`，再 `git -C W commit -m 'D-192: autoMode 支援 $defaults，各來源改為串接（試跑）'`（用單引號）。不 amend、不 push。
3. **用 Edit 寫進本檔**（只印在對話裡不算完成）：把檔尾的 `REPLY-PENDING` 換成 commit hash、`git show --stat HEAD` 原始輸出與未完成事項。沒有做的檢查照實寫「沒有做」。

## Reply

**Commit hash：** `8197cc585ffbbf090b2ff109812e5b5080402fcf`

**`git show --stat HEAD` 原始輸出：**
```
commit 8197cc585ffbbf090b2ff109812e5b5080402fcf
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 17:54:07 2026 +0800

    D-192: autoMode 支援 $defaults，各來源改為串接（試跑）

 docs/usage.md                                      |   6 +-
 .../src/commands/auto_mode/config.rs               |  10 +-
 .../src/commands/auto_mode/critique.rs             |  43 +++---
 .../oh-my-moda-cli/src/commands/auto_mode/mod.rs   |  13 --
 .../oh-my-moda-cli/src/commands/auto_mode/tests.rs |   8 +-
 .../oh-my-moda-cli/tests/d192_auto_mode_merge.rs   | 149 +++++++++++++++++++++
 .../crates/oh-my-moda-config/src/auto_mode.rs      |  14 ++
 .../oh-my-moda-config/src/auto_mode/resolve.rs     |  80 +++++++++++
 .../oh-my-moda-config/src/settings/layer_merge.rs  |   6 +-
 9 files changed, 282 insertions(+), 47 deletions(-)
```

**自查輸出（與預期一致）：**
- `git status --short`：7 個 M、2 個 ??（`oh-my-moda/crates/oh-my-moda-config/src/auto_mode/resolve.rs` 與 `.../cli/tests/d192_auto_mode_merge.rs` 為新增）
- `git diff`：已貼上（與 handoff 步驟 1～6 一致）
- `grep -rn 'auto_mode::effective\|effective(&user' C/oh-my-moda-cli/src/commands/auto_mode`：無輸出（已清除）
- `grep -c 'auto_mode' C/oh-my-moda-config/src/settings/layer_merge.rs`：6

**未完成事項：** 無。所有檢查均已完成；試跑性質，不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
