# SA-331-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-331 第二步：辨識技能的內嵌命令並支援 `disableSkillShellExecution`（REQ-302 FR-302-01、07）。接續 SA-331-swe-ommd 的 711b03072。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd`（分支 `SA-331-2-swe-ommd`，已建好）。

## 需求
- 辨識兩種寫法：行內命令（驚嘆號在行首或空白之後），以及整塊是一個命令的區塊。
- 停用時每個命令換成固定文字，技能照常送出。判定順序：managed、`--settings`、local，再來是使用者或專案任一為 `true`。
- 沒有停用時維持現狀：不執行，原文送給模型。
- 不做：執行命令、權限判定、其他變數。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 10 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/skill_shell.rs`
```
//! SA-331（REQ-302 FR-302-07）：`disableSkillShellExecution`，停用技能的內嵌命令。

use super::broken_files::{LayerFile, read_layer_file};
use std::path::PathBuf;
use std::sync::Once;

const KEY: &str = "disableSkillShellExecution";

/// 依現行設定檔判定；設定值有誤時在 stderr 警告一次。
pub fn disabled() -> bool {
    static WARNED: Once = Once::new();
    let layers: Vec<_> = super::resolve_managed_settings().into_iter().chain(super::candidate_settings_paths()).collect();
    let (disabled, warnings) = from_layers(&layers);
    if !warnings.is_empty() {
        WARNED.call_once(|| crate::terminal_output::print(|| warnings.iter().for_each(|w| eprintln!("Warning: {w}"))));
    }
    disabled
}

/// managed 為 `true` 就停用；否則以 `--settings`、local 的值為準；再來是使用者層或專案層任一為 `true`。
/// `layers` 為高到低的優先順序。回傳 (是否停用, 警告)。
fn from_layers(layers: &[(String, PathBuf)]) -> (bool, Vec<String>) {
    let mut warnings = Vec::new();
    let (mut managed, mut decided, mut any) = (false, None, false);
    for (layer, path) in layers {
        let value = match read_layer_file(layer, path) {
            LayerFile::Object(mut obj) => obj.remove(KEY),
            // 檔案錯誤已由設定載入流程回報；無法確定 managed 的值時停用。
            LayerFile::Broken(_) => {
                managed |= layer == "managed";
                None
            }
            LayerFile::Absent => None,
        };
        let Some(value) = value else { continue };
        let flag = value.as_bool();
        if flag.is_none() {
            let effect = if layer == "managed" { "treated as true" } else { "ignored" };
            warnings.push(format!("{KEY} in {path:?} must be true or false; {effect}"));
        }
        match layer.as_str() {
            "managed" => managed |= flag.unwrap_or(true),
            "custom" | "local" => decided = decided.or(flag),
            _ => any |= flag == Some(true),
        }
    }
    (managed || decided.unwrap_or(any), warnings)
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/skill_shell/tests.rs`
```
use super::from_layers;
use serde_json::{Value, json};

/// 各層的值寫成設定檔後判定；回傳 (是否停用, 警告數)。
fn judge(values: &[(&str, Value)]) -> (bool, usize) {
    let dir = tempfile::tempdir().unwrap();
    let layers: Vec<_> = values
        .iter()
        .enumerate()
        .map(|(i, (layer, value))| {
            let path = dir.path().join(format!("{i}.json"));
            std::fs::write(&path, json!({"disableSkillShellExecution": value}).to_string()).unwrap();
            (layer.to_string(), path)
        })
        .collect();
    let (disabled, warnings) = from_layers(&layers);
    (disabled, warnings.len())
}

/// AC-302-06：S11、S12、S19～S22。
#[test]
fn layers_follow_claude_code() {
    let (on, off) = (json!(true), json!(false));
    let cases = [
        (vec![], false),
        (vec![("project", &on)], true),
        (vec![("managed", &on), ("local", &off)], true),
        (vec![("project", &off), ("user", &on)], true),
        (vec![("project", &on), ("user", &off)], true),
        (vec![("local", &off), ("project", &on), ("user", &on)], false),
        (vec![("local", &on), ("project", &off)], true),
        (vec![("custom", &off), ("local", &on)], false),
        (vec![("managed", &off), ("user", &on)], true),
    ];
    for (layers, want) in cases {
        let layers: Vec<_> = layers.into_iter().map(|(layer, value)| (layer, value.clone())).collect();
        assert_eq!(judge(&layers), (want, 0), "{layers:?}");
    }
}

#[test]
fn values_that_are_not_boolean_warn() {
    assert_eq!(judge(&[("managed", json!("false"))]), (true, 1));
    assert_eq!(judge(&[("local", json!("true")), ("user", json!(1))]), (false, 2));
    assert_eq!(judge(&[("local", json!(0)), ("project", json!(true))]), (true, 1));
}

#[test]
fn an_unreadable_managed_file_disables() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.json");
    std::fs::write(&path, "{").unwrap();
    assert!(from_layers(&[("managed".to_string(), path.clone())]).0);
    assert!(!from_layers(&[("user".to_string(), path)]).0);
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/shell.rs`
```
//! SA-331（REQ-302）：技能內文的內嵌命令。目前只辨識語法（FR-302-01）與停用（FR-302-07），還不執行。

use crate::skill_catalog::{SkillEntry, SkillSource};
use oh_my_moda_config::settings::skill_shell;

/// 停用時代替每個命令的文字。
pub(super) const DISABLED: &str = "[shell command execution disabled by policy]";
const NEWLINE: char = 10u8 as char;
const FENCE: &str = "```";

/// 內文的一段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Segment<'a> {
    Text(&'a str),
    Command(&'a str),
}

/// 技能內文的各段；沒有停用內嵌命令時整份為文字，命令保留原文。
pub(super) fn prepare(skill: &SkillEntry) -> Vec<Segment<'_>> {
    let segments = split(&skill.body);
    let has_command = segments.iter().any(|s| matches!(s, Segment::Command(_)));
    if has_command && skill.source != SkillSource::Builtin && skill_shell::disabled() {
        return segments;
    }
    vec![Segment::Text(&skill.body)]
}

/// 依內嵌命令切開內文。
fn split(body: &str) -> Vec<Segment<'_>> {
    let mut out = Vec::new();
    let mut start = 0;
    for (at, _) in body.match_indices('!') {
        let Some((from, to, command)) = inline(body, at).or_else(|| block(body, at)) else { continue };
        if from < start || command.trim().is_empty() {
            continue;
        }
        out.extend([Segment::Text(&body[start..from]), Segment::Command(command)]);
        start = to;
    }
    out.push(Segment::Text(&body[start..]));
    out
}

/// 單行命令：驚嘆號在行首或空白之後，後面接反引號包住的命令。回傳 (開頭, 結尾, 命令)。
fn inline(body: &str, at: usize) -> Option<(usize, usize, &str)> {
    if body[..at].chars().next_back().is_some_and(|c| !c.is_whitespace()) {
        return None;
    }
    let rest = body[at + 1..].strip_prefix('`')?;
    let end = rest.find(['`', NEWLINE]).filter(|end| rest[*end..].starts_with('`'))?;
    Some((at, at + 2 + end + 1, &rest[..end]))
}

/// 以三個反引號加驚嘆號開頭的區塊；整塊是一個命令，圍欄一併移除。
fn block(body: &str, at: usize) -> Option<(usize, usize, &str)> {
    let before = body[..at].strip_suffix(FENCE)?;
    let (rest_of_line, after) = body[at + 1..].split_once(NEWLINE)?;
    if !(before.is_empty() || before.ends_with(NEWLINE)) || !rest_of_line.trim().is_empty() {
        return None;
    }
    let first = body.len() - after.len();
    let mut line_start = 0;
    for line in after.split_inclusive(NEWLINE) {
        if line.trim_end() == FENCE {
            return Some((before.len(), first + line_start + FENCE.len(), after[..line_start].trim_end()));
        }
        line_start += line.len();
    }
    None
}

#[cfg(test)]
mod tests;
```

## 步驟 4：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/shell/tests.rs`
```
use super::Segment::{Command, Text};
use super::split;

/// 以換行接起來。
fn lines(lines: &[&str]) -> String {
    lines.join(&super::NEWLINE.to_string())
}

/// S1、S2：驚嘆號必須在行首或空白之後。
#[test]
fn inline_commands() {
    assert_eq!(split("X !`echo hi` Y"), [Text("X "), Command("echo hi"), Text(" Y")]);
    assert_eq!(split("!`a` !`b`"), [Text(""), Command("a"), Text(" "), Command("b"), Text("")]);
    let next_line = lines(&["中文", "!`a`"]);
    assert_eq!(split(&next_line)[1], Command("a"));
    for literal in ["K=!`echo no`", "wow! `a`", "!`open", "!``", "!` `", "a ! b", "!"] {
        assert_eq!(split(literal), [Text(literal)], "{literal}");
    }
    let broken = lines(&["!`a", "b`"]);
    assert_eq!(split(&broken), [Text(broken.as_str())]);
}

/// S3：整個區塊是一個命令。
#[test]
fn command_blocks() {
    let body = lines(&["A", "```!", "echo one", "echo `two` !`x`", "```", "B"]);
    let parts = split(&body);
    assert_eq!(parts.len(), 3, "{parts:?}");
    assert_eq!(parts[1], Command(lines(&["echo one", "echo `two` !`x`"]).as_str()));
    let Text(rest) = parts[2] else { panic!("{parts:?}") };
    assert_eq!(rest.trim(), "B");
    for literal in [lines(&["```!", "echo"]), lines(&["```! sh", "echo", "```"]), lines(&["x```!", "echo", "```"])] {
        assert_eq!(split(&literal), [Text(literal.as_str())], "{literal}");
    }
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings.rs`（1 處，用 Edit）

1. 舊：
```
mod skills;
```
新：
```
mod skills;
pub mod skill_shell;
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/arguments.rs`（3 處，用 Edit）

1. 舊：
```
use slot::Slot;
```
新：
```
use super::shell::{DISABLED, Segment};
use slot::Slot;
```

2. 舊：
```
pub(super) fn expand(body: &str, args: &str, names: Names) -> String {
    let words = split_words(args);
    let mut out = String::with_capacity(body.len() + args.len());
```
新：
```
/// 代入 `body` 的占位符，寫到 `out`；回傳是否有占位符收到參數。
fn fill(body: &str, args: &str, words: &[String], names: Names, out: &mut String) -> bool {
```

3. 舊：
```
    out.push_str(rest);
    if !used
```
新：
```
    out.push_str(rest);
    used
}

/// 展開各段並接起來；命令段換成停用的文字，其中的占位符仍算收到參數。
pub(super) fn expand(segments: &[Segment], args: &str, names: Names) -> String {
    let words = split_words(args);
    let mut out = String::new();
    let mut used = false;
    for segment in segments {
        match segment {
            Segment::Text(text) => used |= fill(text, args, &words, names, &mut out),
            Segment::Command(command) => {
                used |= fill(command, args, &words, names, &mut String::new());
                out.push_str(DISABLED);
            }
        }
    }
    if !used
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/arguments/tests.rs`（3 處，用 Edit）

1. 舊：
```
use super::Names;

fn expand(body: &str, args: &str) -> String {
    super::expand(body, args, Names::default())
}
```
新：
```
use super::{DISABLED, Names, Segment};

fn expand(body: &str, args: &str) -> String {
    super::expand(&[Segment::Text(body)], args, Names::default())
}

/// FR-302-07：命令換成固定文字；命令中的占位符算收到參數，不另外附加。
#[test]
fn disabled_commands() {
    let segments = [Segment::Text("$0 "), Segment::Command("echo $1"), Segment::Text(" end")];
    assert_eq!(super::expand(&segments, "a b", Names::default()), format!("a {DISABLED} end"));
    assert_eq!(super::expand(&segments[1..], "a b", Names::default()), format!("{DISABLED} end"));
}
```

2. 舊：
```
super::expand(body, args, names)
```
新：
```
super::expand(&[Segment::Text(body)], args, names)
```

3. 舊：
```
super::expand("${CLAUDE_SKILL_DIR}", "x", names)
```
新：
```
super::expand(&[Segment::Text("${CLAUDE_SKILL_DIR}")], "x", names)
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill.rs`（2 處，用 Edit）

1. 舊：
```
mod messages;
```
新：
```
mod messages;
mod shell;
```

2. 舊：
```
arguments::expand(&call.skill.body, &call.args, names)
```
新：
```
arguments::expand(&shell::prepare(&call.skill), &call.args, names)
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d103_skill_tool.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn ac_291_10_appends
```
新：
```
/// SA-331（AC-302-06 S11、S21）：停用時命令換成固定文字，其餘照常送出；local 層可以取消。
#[test]
fn ac_302_06_disabled_shell_commands_are_replaced() {
    let env = Env::new();
    let newline = char::from(10).to_string();
    let lines = ["---", "description: d", "---", "A !`touch zz` B", "```!", "touch zz", "```", "C"];
    env.project_skill("sh", &lines.join(&newline));
    env.settings(json!({"disableSkillShellExecution": true}));
    let off = "[shell command execution disabled by policy]";
    let (_, _, follow) = env.call(&[], "sh", "");
    assert!(follow[0].ends_with(&[format!("A {off} B").as_str(), off, "C"].join(&newline)), "{follow:?}");
    assert!(!env.project.path().join("zz").exists());

    let local = env.project.path().join(".claude/settings.local.json");
    write(&local, &json!({"disableSkillShellExecution": false}).to_string());
    let (_, _, follow) = env.call(&[], "sh", "");
    assert!(follow[0].ends_with(&lines[3..].join(&newline)), "{follow:?}");
}

#[test]
fn ac_291_10_appends
```

## 步驟 10：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's/換成技能目錄。沒有對應參數的寫法保留原文。$/換成技能目錄。沒有對應參數的寫法保留原文。內嵌命令（驚嘆號接反引號，或三個反引號加驚嘆號開頭的區塊）目前不執行，原文會送給模型；設定 `disableSkillShellExecution: true` 後，每個命令換成 `[shell command execution disabled by policy]`。managed 設為 `true` 時不能取消；local 設定檔與 `--settings` 的值優先於使用者與專案設定，使用者與專案設定任一為 `true` 就停用。/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 11：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd status --short`（應為 6 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd commit -m 'SA-331: 支援停用技能的內嵌命令（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd show --stat HEAD`（應為 10 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-331-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
93d96bc60 （含退回修正 1）

status --short（無輸出）
show --stat HEAD：10 個檔（docs/usage.md, tool/skill.rs, arguments.rs, arguments/tests.rs, shell.rs, shell/tests.rs, d103_skill_tool.rs, settings.rs, skill_shell.rs, skill_shell/tests.rs）
未跑測試

## 退回修正 1

`arguments/tests.rs` 第 48 行不該改：那裡呼叫的是測試自己的 `expand(body, args)`。其他 9 個檔案都正確，不要動。

1. 改回這一行：
```
sed -i '48s/expand(&.Segment::Text(body)., args)/expand(body, args)/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/arguments/tests.rs
```
2. 核對校驗碼：
```
sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/arguments/tests.rs
```
預期值：`49770a303a1612cb49bbad5059aaab1ff90cebb9d65358cb73093ed4facc2689`。**不同就停下來回報，不要自行改檔，不要提交。**
3. 相同才提交：
```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd commit -am "SA-331: 改回測試中的一行（試跑）" && git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-2-swe-ommd log --oneline -1
```
