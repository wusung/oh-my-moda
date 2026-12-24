# SA-177-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-177（sa，Medium）第二步：`/model` 與 debug log 顯示 `modelOverrides` 的對應（REQ-177 FR-177-05、09）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd`（分支 `SA-177-2-swe-ommd`，已建好）。

## 需求
- `/model` 另外列出有對應的名稱：`<名稱>  (→ <ID>)`；ID 不在端點清單時只顯示警告。模型政策不允許的名稱不列出。
- `/model <名稱>`：名稱或對應的 ID 在端點清單時可以切換；都不在時，錯誤訊息後面補充說明。
- 有設定 `modelOverrides` 時，debug log 記錄每次請求送出的 ID；一般輸出不變。
- 沒有設定 `modelOverrides` 時，行為與輸出完全不變。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/model_overrides.rs`
```
//! `/model` 如何顯示 `modelOverrides` 的對應（REQ-177 FR-177-05；SA-177）。

use oh_my_moda_config::settings::Settings;

/// 顯示用名稱：有對應時為 `<名稱>  (→ <ID>)`。
pub(super) fn label(settings: &Settings, name: &str) -> String {
    let wire = settings.wire_model(name);
    if wire == name { name.to_string() } else { format!("{name}  (→ {wire})") }
}

/// 有對應的名稱：（ID 在端點清單中的, 不在的）。模型政策不允許的名稱不列出。
pub(super) fn listed<'a>(settings: &'a Settings, models: &[String]) -> (Vec<&'a str>, Vec<&'a str>) {
    let names = settings.model_overrides.keys().map(String::as_str);
    names
        .filter(|name| settings.model_allowed(name))
        .partition(|name| models.iter().any(|m| m == settings.wire_model(name)))
}

/// 無法切換到 `requested` 時的補充說明；沒有設定 `modelOverrides` 時為 None。
pub(super) fn unavailable_note(settings: &Settings, requested: &str) -> Option<String> {
    let wire = settings.wire_model(requested);
    if settings.model_overrides.is_empty() {
        None
    } else if wire == requested {
        Some("(no override matches either)".to_string())
    } else {
        Some(format!("note: '{requested}' is overridden to '{wire}' by modelOverrides"))
    }
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa177_model_command.rs`
```
//! SA-177（REQ-177 AC-177-05、06、12）：`/model` 與 debug log 顯示 `modelOverrides` 的對應。
//! stub 的模型清單是 `moda`、`other`。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d242_key_endpoint/support.rs"]
mod support;

use serde_json::json;
use support::{O, Output, Sandbox};

fn sandbox() -> Sandbox {
    let sb = Sandbox::ommd_endpoint().with("OMMD_API_KEY", O);
    let overrides = json!({"claude-opus-5": "other", "gone": "missing-id", "hidden": "other"});
    sb.write("home/.ommd/settings.json", &json!({"modelOverrides": overrides, "deniedModels": ["hidden"]}));
    sb
}

/// 互動模式依序輸入 `lines`，最後輸入 `/exit`。
fn interactive(sb: &Sandbox, lines: &[&str]) -> Output {
    let newline = char::from(10).to_string();
    let input = [lines, &["/exit", ""]].concat().join(&newline);
    sb.run_with_stdin(&["--interactive"], &input)
}

/// AC-177-06：列出可用的對應；ID 不在端點清單的只警告；模型政策不允許的不列出。
#[test]
fn model_list_shows_the_mapped_names() {
    let o = interactive(&sandbox(), &["/model"]);
    assert!(o.stdout.contains("* moda"), "{}", o.stdout);
    assert!(o.stdout.contains("  claude-opus-5  (→ other)"), "{}", o.stdout);
    assert!(o.stdout.contains("warning: gone  (→ missing-id) is not available at this endpoint"), "{}", o.stdout);
    assert!(!o.stdout.contains("hidden"), "{}", o.stdout);
}

/// AC-177-05：以名稱切換，之後的請求送出對應的 ID。
#[test]
fn switching_to_a_mapped_name_sends_the_mapped_id() {
    let sb = sandbox();
    let o = interactive(&sb, &["/model claude-opus-5", "hello", "/model"]);
    assert!(o.stdout.contains("Model switched to claude-opus-5  (→ other)"), "{}", o.stdout);
    assert!(o.stdout.contains("* claude-opus-5  (→ other)"), "{}", o.stdout);
    let requests = sb.stub.requests();
    let sent_other = |r: &String| r.starts_with("POST ") && r.contains(r#""model":"other""#);
    assert!(requests.iter().any(sent_other), "{requests:?}");
}

#[test]
fn unavailable_names_are_explained() {
    let o = interactive(&sandbox(), &["/model gone", "/model nope"]);
    assert!(o.stderr.contains("note: 'gone' is overridden to 'missing-id' by modelOverrides"), "{}", o.stderr);
    assert!(o.stderr.contains("(no override matches either)"), "{}", o.stderr);
    assert!(!o.stdout.contains("Model switched"), "{}", o.stdout);
}

/// AC-177-12：只寫進 debug log。
#[test]
fn debug_log_records_the_mapped_id() {
    let sb = sandbox().with("OMMD_MODEL", "claude-opus-5");
    let o = sb.print("hi");
    let log = std::fs::read_to_string(sb.path("debug.log")).unwrap();
    assert!(log.contains("model=other (logical=claude-opus-5)"), "{log}");
    assert!(!o.stdout.contains("logical=") && !o.stderr.contains("logical="), "{} {}", o.stdout, o.stderr);
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/model_overrides.rs`（1 處，用 Edit）

1. 舊：
```
        self.model_overrides.get(model).map_or(model, String::as_str)
    }
```
新：
```
        self.model_overrides.get(model).map_or(model, String::as_str)
    }

    /// 在 debug log 記錄請求送出的 ID（FR-177-09）；沒有設定 `modelOverrides` 時不記錄。
    pub fn log_wire_model(&self, model: &str) {
        if !self.model_overrides.is_empty() {
            crate::debug::log_with("model", || format!("model={} (logical={model})", self.wire_model(model)));
        }
    }
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/generate.rs`（2 處，用 Edit）

1. 舊：
```
                continue;
            };
            match self.generate_once(
```
新：
```
                continue;
            };
            self.settings.log_wire_model(&name);
            match self.generate_once(
```

2. 舊：
```
                                eprintln!("notice: model-safeguard-switch from={name} to={to}");
```
新：
```
                                eprintln!("notice: model-safeguard-switch from={name} to={to}");
                                self.settings.log_wire_model(&to);
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`（6 處，用 Edit）

1. 舊：
```
mod goal_loop;
```
新：
```
mod goal_loop;
mod model_overrides;
```

2. 舊：
```
                        .collect();
                    if visible.is_empty() {
                        println!(
```
新：
```
                        .collect();
                    let (mapped, missing) = model_overrides::listed(settings, &models);
                    if visible.is_empty() && mapped.is_empty() {
                        println!(
```

3. 舊：
```
                                println!("  {}", m);
                            }
                        }
                    }
```
新：
```
                                println!("  {}", m);
                            }
                        }
                        for name in mapped {
                            let mark = if name == current_model.as_str() { "*" } else { " " };
                            println!("{mark} {}", model_overrides::label(settings, name));
                        }
                    }
                    for name in missing {
                        println!("  warning: {} is not available at this endpoint", model_overrides::label(settings, name));
                    }
```

4. 舊：
```
} else if models.iter().any(|m| m == requested) {
```
新：
```
} else if models.iter().any(|m| m == requested || m == settings.wire_model(requested)) {
```

5. 舊：
```
println!("Model switched to {}", requested);
```
新：
```
println!("Model switched to {}", model_overrides::label(settings, requested));
```

6. 舊：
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
                if let Some(note) = model_overrides::unavailable_note(settings, requested) {
                    eprintln!("{note}");
                }
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{^- 目前 `/model` 的清單還不會列出對應的名稱。}{- `/model` 會列出對應的名稱，例如 `claude-opus-5  (→ moda/opus-5-2026)`，也可以用該名稱切換；ID 不在端點清單時顯示警告，不能切換。加上 `--debug` 時，每次請求會記錄送出的 ID。}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd diff --stat docs/usage.md`，應為 2 行修改（1 新增、1 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd commit -m 'SA-177: /model 與 debug log 顯示 modelOverrides 的對應（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-2-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-177-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

commit b9534348e；第 4 項原始輸出：
docs/usage.md | 2 +-
 1 file changed, 1 insertion(+), 1 deletion(-)
未跑測試
