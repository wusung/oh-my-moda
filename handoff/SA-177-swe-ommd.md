# SA-177（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-177（sa，Medium）第一步：設定 `modelOverrides`，請求改送對應後的模型 ID（REQ-177 FR-177-01～04、06～08、10、11）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd`（分支 `SA-177-swe-ommd`，已建好）。

## 需求
- `modelOverrides` 是「模型名稱 → 送往端點的 ID」的物件。無效的條目略過並警告，最多 256 條；不是物件時視為未設並警告。
- managed 有設定時整組以 managed 為準；file 各層逐鍵合併。
- 模型請求、模型上限查詢與 fallback 鏈都送對應後的 ID；顯示與模型政策仍用原名稱。
- `--model` 以對應後的 ID 比對端點清單，失敗訊息另附對應說明。
- 不做：`/model` 清單（FR-177-05）、debug 記錄（FR-177-09）。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 14 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/model_overrides.rs`
```
//! 模型名稱與送往端點的模型 ID 的對應（REQ-177 FR-177-02、03；SA-177）。

use std::collections::BTreeMap;
use std::sync::Arc;

/// 沒有對應的名稱原樣送出。內容不變，複製模型 client 時共用。
#[derive(Debug, Clone, Default)]
pub struct ModelOverrides(Arc<BTreeMap<String, String>>);

impl ModelOverrides {
    /// `model` 送往端點時使用的 ID。
    pub fn wire<'a>(&'a self, model: &'a str) -> &'a str {
        self.0.get(model).map_or(model, String::as_str)
    }
}

impl From<BTreeMap<String, String>> for ModelOverrides {
    fn from(entries: BTreeMap<String, String>) -> Self {
        Self(Arc::new(entries))
    }
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/model_overrides.rs`
```
//! `modelOverrides`：模型名稱 → 送往端點的模型 ID（REQ-177；SA-177）。
//!
//! 只影響請求送出的 ID；顯示、模型政策與 fallback 鏈仍用原本的名稱。
//! file 各層逐鍵合併；managed 有設定時整組以 managed 為準（FR-177-11）。

use super::Settings;
use serde_json::{Map, Value};

const KEY: &str = "modelOverrides";
/// 條目上限（NFR-177-02）。
const MAX_ENTRIES: usize = 256;

impl Settings {
    /// `model` 送往端點時使用的 ID；沒有對應時為原名稱。
    pub fn wire_model<'a>(&'a self, model: &'a str) -> &'a str {
        self.model_overrides.get(model).map_or(model, String::as_str)
    }
}

/// 移除 `modelOverrides` 中無效的部分，回傳每一項的原因（只含名稱，不含值）。
/// 原因開頭的 `modelOverrides[名稱]` 不是欄位路徑，合併時不會連帶移除其他條目。
pub(super) fn drop_invalid(obj: &mut Map<String, Value>) -> Vec<String> {
    let mut problems = Vec::new();
    match obj.get_mut(KEY) {
        None => return problems,
        Some(Value::Object(entries)) => {
            entries.retain(|name, id| {
                let valid = !name.is_empty() && id.as_str().is_some_and(|id| !id.is_empty());
                if !valid {
                    problems.push(format!("{KEY}[{name}]：名稱與模型 ID 都必須是非空字串，已略過"));
                }
                valid
            });
            let extra: Vec<String> = entries.keys().skip(MAX_ENTRIES).cloned().collect();
            for name in &extra {
                entries.remove(name);
            }
            if !extra.is_empty() {
                problems.push(format!("{KEY}[]：超過 {MAX_ENTRIES} 個條目，已略過 {} 個", extra.len()));
            }
            return problems;
        }
        Some(_) => problems.push(format!("{KEY}：必須是 JSON 物件")),
    }
    obj.remove(KEY);
    problems
}

#[cfg(test)]
mod tests;
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/model_overrides/tests.rs`
```
use super::*;
use serde_json::json;
use std::path::Path;

fn object(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

/// AC-177-07、08：無效的條目各有一個原因，其他條目保留；不是物件時整個不採用。
#[test]
fn invalid_entries_are_dropped_one_by_one() {
    let mut obj = object(json!({"modelOverrides": {"a.1": "x", "b": 123, "c": "", "": "y"}}));
    let problems = drop_invalid(&mut obj);
    assert_eq!(obj["modelOverrides"], json!({"a.1": "x"}));
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(problems.iter().any(|p| p.starts_with("modelOverrides[b]：")), "{problems:?}");

    let mut obj = object(json!({"modelOverrides": "text", "vim": {}}));
    assert_eq!(drop_invalid(&mut obj).len(), 1);
    assert!(!obj.contains_key(KEY) && obj.contains_key("vim"));
    assert!(drop_invalid(&mut object(json!({}))).is_empty());
}

#[test]
fn entries_over_the_limit_are_dropped() {
    let entries: Map<String, Value> = (0..MAX_ENTRIES + 2).map(|i| (format!("m{i}"), json!("x"))).collect();
    let mut obj = object(json!({"modelOverrides": entries}));
    let problems = drop_invalid(&mut obj);
    assert_eq!(obj["modelOverrides"].as_object().unwrap().len(), MAX_ENTRIES);
    assert!(problems.len() == 1 && problems[0].contains("已略過 2 個"), "{problems:?}");
}

#[test]
fn wire_model_falls_back_to_the_name() {
    let obj = object(json!({"modelOverrides": {"claude-opus-5": "moda/opus-5-2026"}}));
    let settings = Settings::from_obj(obj, Path::new("settings.json")).settings;
    assert_eq!(settings.wire_model("claude-opus-5"), "moda/opus-5-2026");
    assert_eq!(settings.wire_model("other"), "other");
    assert_eq!(Settings::default().wire_model("claude-opus-5"), "claude-opus-5");
}
```

## 步驟 4：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa177_model_overrides.rs`
```
//! SA-177（REQ-177 AC-177-01、03、07～09）：`modelOverrides`。隔離 HOME、假金鑰、本機 stub。
//! stub 的模型清單是 `moda`、`other`。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d242_key_endpoint/support.rs"]
mod support;

use serde_json::{Value, json};
use support::{FAIL_MAIN, O, Sandbox};

const USER: &str = "home/.ommd/settings.json";

fn sandbox(settings: Value) -> Sandbox {
    let sb = Sandbox::ommd_endpoint().with("OMMD_API_KEY", O);
    sb.write(USER, &settings);
    sb
}

/// 每個 POST 請求的 `model`，連續相同的只算一次。
fn sent(sb: &Sandbox) -> Vec<String> {
    let requests = sb.stub.requests();
    let posts = requests.iter().filter(|r| r.starts_with("POST "));
    let bodies = posts.filter_map(|r| serde_json::from_str::<Value>(r.lines().last()?).ok());
    let mut models: Vec<String> = bodies.filter_map(|b| Some(b["model"].as_str()?.to_string())).collect();
    models.dedup();
    models
}

#[test]
fn requests_use_the_mapped_id() {
    let overrides = json!({"modelOverrides": {"claude-opus-5": "other"}});
    let sb = sandbox(overrides.clone());
    let o = sb.run(&["--model", "claude-opus-5", "-p", "hi"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_eq!(sent(&sb), ["other"], "{}", o.stderr);

    // OpenAI 相容端點，模型來自環境變數。
    let sb = sandbox(overrides).with("OMMD_MODEL", "claude-opus-5");
    let o = sb.run(&["agent-prompt", "general-purpose", "hi"]);
    assert_eq!(sent(&sb), ["other"], "{}", o.stderr);
}

/// AC-177-03：訊息含兩個名稱與可用清單，不送出對話請求。
#[test]
fn unknown_mapped_id_is_rejected_for_the_model_flag() {
    let sb = sandbox(json!({"modelOverrides": {"claude-opus-5": "missing-id"}}));
    let o = sb.run(&["--model", "claude-opus-5", "-p", "hi"]);
    assert_eq!(o.code, Some(1), "{}", o.stderr);
    assert!(sent(&sb).is_empty());
    assert!(o.stderr.contains("note: 'claude-opus-5' is overridden to 'missing-id' by modelOverrides"), "{}", o.stderr);
    assert!(o.stderr.contains("  moda"), "{}", o.stderr);
}

/// FR-177-11：managed 有設定時整組以 managed 為準，不與使用者層合併。
#[test]
fn managed_overrides_replace_the_user_ones() {
    let user = json!({"modelOverrides": {"claude-opus-5": "moda", "claude-haiku-5": "moda"}});
    let run = |model: &str| {
        let sb = sandbox(user.clone()).with("OMMD_MODEL", model);
        sb.write("managed.json", &json!({"modelOverrides": {"claude-opus-5": "other"}}));
        sb.run(&["-p", "hi"]);
        sent(&sb)
    };
    assert_eq!(run("claude-opus-5"), ["other"]);
    assert_eq!(run("claude-haiku-5"), ["claude-haiku-5"]);
}

/// AC-177-07、08。
#[test]
fn invalid_settings_only_warn() {
    let sb = sandbox(json!({"modelOverrides": {"x": 123, "claude-opus-5": "other"}})).with("OMMD_MODEL", "claude-opus-5");
    let o = sb.run(&["-p", "hi"]);
    assert_eq!((o.code, sent(&sb)), (Some(0), vec!["other".to_string()]), "{}", o.stderr);
    assert!(o.stderr.contains("modelOverrides[x]"), "{}", o.stderr);

    let sb = sandbox(json!({"modelOverrides": "text"}));
    let o = sb.run(&["-p", "hi"]);
    assert_eq!((o.code, sent(&sb)), (Some(0), vec!["moda".to_string()]), "{}", o.stderr);
    assert!(o.stderr.contains("modelOverrides：必須是 JSON 物件"), "{}", o.stderr);
}

/// AC-177-09：fallback 鏈的每個模型各自對應。
#[test]
fn fallback_models_are_mapped_too() {
    let settings = json!({"fallbackModel": ["b"], "modelOverrides": {"a": "moda", "b": "other"}});
    let sb = sandbox(settings).with("OMMD_MODEL", "a");
    let o = sb.run(&["-p", FAIL_MAIN]);
    assert_eq!(sent(&sb), ["moda", "other"], "{}", o.stderr);
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings.rs`（3 處，用 Edit）

1. 舊：
```
pub mod layer_merge;
```
新：
```
pub mod layer_merge;
mod model_overrides; // SA-177
```

2. 舊：
```
    pub fallback_model: Option<Vec<String>>,
```
新：
```
    pub fallback_model: Option<Vec<String>>,
    /// 模型名稱 → 送往端點的 ID（REQ-177）；查詢用 [`Settings::wire_model`]。
    #[serde(default, rename = "modelOverrides")]
    pub model_overrides: std::collections::BTreeMap<String, String>,
```

3. 舊：
```
                fallback_model: None,
```
新：
```
                fallback_model: None,
                model_overrides: Default::default(),
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/from_file.rs`（2 處，用 Edit）

1. 舊：
```
        macro_rules! section {
```
新：
```
        failures.extend(super::model_overrides::drop_invalid(&mut obj)); // SA-177：同上
        macro_rules! section {
```

2. 舊：
```
            model_policy_raw,
```
新：
```
            model_policy_raw,
            model_overrides: section!("modelOverrides", std::collections::BTreeMap<String, String>),
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge.rs`（2 處，用 Edit）

1. 舊：
```
        keybindings: "keybindings",
```
新：
```
        keybindings: "keybindings",
        model_overrides: "modelOverrides",
```

2. 舊：
```
        super::http_hook::drop_null_limits(&mut obj); // D-203
```
新：
```
        super::http_hook::drop_null_limits(&mut obj); // D-203
        super::model_overrides::drop_invalid(&mut obj); // SA-177：無效條目不覆蓋低層的值
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod model_limits;
```
新：
```
pub mod model_limits;
pub mod model_overrides;
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs`（8 處，用 Edit）

1. 舊：
```
    model: String,
    timeouts: ClientTimeouts,
    retry: Retrier,
```
新：
```
    model: String,
    overrides: ModelOverrides,
    timeouts: ClientTimeouts,
    retry: Retrier,
```

2. 舊：
```
            model,
            timeouts,
```
新：
```
            model,
            overrides: ModelOverrides::default(),
            timeouts,
```

3. 舊：
```
    /// 固定預設（D-048 critique；
```
新：
```
    /// 模型名稱與送出 ID 的對應（REQ-177）；[`Model::model_name`] 仍回傳原名稱。
    pub fn with_model_overrides(mut self, overrides: ModelOverrides) -> Self {
        self.overrides = overrides;
        self
    }

    /// 固定預設（D-048 critique；
```

4. 舊：
```
        let max_tokens = match self.fixed_max_tokens {
```
新：
```
        let wire_model = self.overrides.wire(&self.model);
        let max_tokens = match self.fixed_max_tokens {
```

5. 舊：
```
Some(&api_key), &self.model).await,
```
新：
```
Some(&api_key), wire_model).await,
```

6. 舊：
```
            "model": self.model,
```
新：
```
            "model": wire_model,
```

7. 舊：
```
Some(&key), &self.model).await.context_window
```
新：
```
Some(&key), self.overrides.wire(&self.model)).await.context_window
```

8. 舊：
```
use crate::max_tokens::{fixed_default_max_tokens, resolve_max_tokens};
```
新：
```
use crate::max_tokens::{fixed_default_max_tokens, resolve_max_tokens};
use crate::model_overrides::ModelOverrides;
```

## 步驟 10：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/moda.rs`（6 處，用 Edit）

1. 舊：
```
    model: Option<String>,
    timeouts: ClientTimeouts,
```
新：
```
    model: Option<String>,
    overrides: ModelOverrides,
    timeouts: ClientTimeouts,
```

2. 舊：
```
            model: None,
            timeouts,
```
新：
```
            model: None,
            overrides: ModelOverrides::default(),
            timeouts,
```

3. 舊：
```
    /// D-064：由呼叫端傳入模型
```
新：
```
    /// 模型名稱與送出 ID 的對應（REQ-177），同 `AnthropicModel::with_model_overrides`。
    pub fn with_model_overrides(mut self, overrides: ModelOverrides) -> Self {
        self.overrides = overrides;
        self
    }

    /// D-064：由呼叫端傳入模型
```

4. 舊：
```
            anyhow::anyhow!("no model configured: set OMMD_MODEL, settings model.name, or --model")
        })?;
```
新：
```
            anyhow::anyhow!("no model configured: set OMMD_MODEL, settings model.name, or --model")
        })?;
        let model = self.overrides.wire(model);
```

5. 舊：
```
        crate::model_limits::limits_for(&self.client, &self.endpoint, Some(&key), self.model.as_deref()?).await.context_window
```
新：
```
        let model = self.overrides.wire(self.model.as_deref()?);
        crate::model_limits::limits_for(&self.client, &self.endpoint, Some(&key), model).await.context_window
```

6. 舊：
```
use crate::max_tokens::resolve_max_tokens;
```
新：
```
use crate::max_tokens::resolve_max_tokens;
use crate::model_overrides::ModelOverrides;
```

## 步驟 11：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/model_access.rs`（2 處，用 Edit）

1. 舊：
```
    AnthropicModel::new(endpoint.url.clone(), None, model)
```
新：
```
    AnthropicModel::new(endpoint.url.clone(), None, model)
        .with_model_overrides(settings.model_overrides.clone().into())
```

2. 舊：
```
        .with_default_model(settings.resolved_model())
```
新：
```
        .with_default_model(settings.resolved_model())
        .with_model_overrides(settings.model_overrides.clone().into())
```

## 步驟 12：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup.rs`（3 處，用 Edit）

1. 舊：
```
    let probe = build_model(settings, Some(requested));
```
新：
```
    let probe = build_model(settings, Some(requested));
    let wire = settings.wire_model(requested);
```

2. 舊：
```
if !models.iter().any(|m| m == requested) {
```
新：
```
if !models.iter().any(|m| m == wire) {
```

3. 舊：
```
                        eprintln!("  {}", m);
                    }
                }
```
新：
```
                        eprintln!("  {}", m);
                    }
                }
                if wire != requested {
                    eprintln!("note: '{requested}' is overridden to '{wire}' by modelOverrides");
                }
```

## 步驟 13：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/statusline.rs`（1 處，用 Edit）

1. 舊：
```
cached_limits(endpoint, &model_id).context_window
```
新：
```
cached_limits(endpoint, agent.settings.wire_model(&model_id)).context_window
```

## 步驟 14：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'print q{### 模型名稱對應到端點的模型 ID：modelOverrides（SA-177）}, chr(10), q{}, chr(10), q{適用於 v0.11.0 起（尚未出版）。}, chr(10), q{}, chr(10), q{端點的模型 ID 與你習慣的名稱不同時，在 `settings.json` 用 `modelOverrides` 對應，例如 `{"modelOverrides": {"claude-opus-5": "moda/opus-5-2026"}}`。之後仍以 `claude-opus-5` 指定模型，請求送出的是 `moda/opus-5-2026`。}, chr(10), q{}, chr(10), q{- 適用於 `--model`、`OMMD_MODEL`、設定檔的模型名稱與 `fallbackModel`。畫面與 `availableModels`、`deniedModels` 仍以原名稱為準。}, chr(10), q{- `--model` 會檢查對應後的 ID 是否在端點的模型清單；其他方式指定的模型不檢查，ID 錯誤時由端點回報。}, chr(10), q{- 條目的名稱或 ID 不是非空字串時，略過該條目並警告；最多 256 個條目。}, chr(10), q{- 使用者、專案等各層逐條目合併。managed 設定檔有 `modelOverrides` 時，只採用 managed 的內容。}, chr(10), q{- **注意：** managed 的 `modelOverrides` 可以把任何模型名稱導向任何後端模型，只應由受信任的管理者設定。}, chr(10), q{- 目前 `/model` 的清單還不會列出對應的名稱。}, chr(10), q{}, chr(10), q{（對應 SA-177）}, chr(10), q{}, chr(10) if index($_, q{### 互動模式依設定選用模型（D-056）})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd diff --stat docs/usage.md`，應為 15 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 15：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd status --short`（應為 10 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd commit -m 'SA-177: 支援 modelOverrides，請求送出對應後的模型 ID（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd show --stat HEAD`（應為 14 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-177-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
d0bbf4ce4；未跑測試。


## 退回修正 1
檢查 commit fc7e16e72 發現 `settings.rs` 新增的 3 行被寫成同一行，換行變成了文字，欄位因此成為註解的一部分，無法編譯。依序用 Bash 逐字執行，每項貼原始輸出。

1. 把這一行換成 3 行。執行：
```
perl -pi -e '$_ = join(chr(10), q{    /// 模型名稱 → 送往端點的 ID（REQ-177）；查詢用 [`Settings::wire_model`]。}, q{    #[serde(default, rename = "modelOverrides")]}, q{    pub model_overrides: std::collections::BTreeMap<String, String>,}, q{}) if index($_, q{（REQ-177）；查詢用})>=0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings.rs
```
2. 執行下列指令：
```
grep -n -A3 -F '（REQ-177）；查詢用' /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings.rs
```
輸出必須與下面 4 行完全相同；不同就停下來回報，不要提交。
```
132:    /// 模型名稱 → 送往端點的 ID（REQ-177）；查詢用 [`Settings::wire_model`]。
133-    #[serde(default, rename = "modelOverrides")]
134-    pub model_overrides: std::collections::BTreeMap<String, String>,
135-    /// Built-in tools to make available (from `--tools` CLI or settings.tools).
```
3. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd diff --stat`，應只有 `settings.rs`，3 行新增、1 行刪除。
4. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd commit -am 'SA-177: 修正 settings.rs 的 modelOverrides 欄位（試跑）'`
5. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-ommd log --oneline -2`，在畫面回報結果後結束。不要跑測試，不要改其他檔案。
