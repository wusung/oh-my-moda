# SA-331（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-331 第一步：技能內文支援具名參數與 `${CLAUDE_SKILL_DIR}`（REQ-302 FR-302-09、FR-302-08 的一部分）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd`（分支 `SA-331-swe-ommd`，已建好）。

## 需求
- frontmatter `arguments`（清單或空白分隔）宣告的名稱依序對應第 N 個參數，例如 `$issue`。
- `${CLAUDE_SKILL_DIR}` 換成技能目錄；不算收到參數，也不再展開。
- 沒有對應參數或沒有宣告的名稱保留原文。
- 不做：內嵌 shell、`disableSkillShellExecution`、其他三個變數、外掛變數、`allowed-tools` 的變數代入。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 10 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/arguments/slot.rs`
```
//! 占位符的辨識：`$ARGUMENTS`、`$N`、具名參數（FR-302-09）與變數（FR-302-08）。

use super::placeholder;

/// 占位符要換成的內容。
#[derive(Clone, Copy)]
pub(super) enum Slot<'a> {
    /// 完整的參數字串。
    All,
    /// 第 N 個參數。
    Index(usize),
    /// 變數的值；不算收到參數。
    Variable(&'a str),
}

/// 展開時可用的名稱。
#[derive(Clone, Copy, Default)]
pub(in crate::tool::skill) struct Names<'a> {
    /// frontmatter `arguments`，依序對應第 N 個參數。
    pub arguments: &'a [String],
    /// `${名稱}` 與它的值。
    pub variables: &'a [(&'a str, &'a str)],
}

/// `s` 以 `$` 開頭；回傳占位符的長度與內容。
pub(super) fn find<'a>(s: &str, names: Names<'a>) -> Option<(usize, Slot<'a>)> {
    if let Some((len, index)) = placeholder(s) {
        return Some((len, index.map_or(Slot::All, Slot::Index)));
    }
    let rest = &s[1..];
    if let Some((name, _)) = rest.strip_prefix('{').and_then(|r| r.split_once('}')) {
        let value = names.variables.iter().find(|(known, _)| *known == name)?.1;
        return Some((name.len() + 3, Slot::Variable(value)));
    }
    let ends = |after: &str| !after.starts_with(|c: char| c.is_alphanumeric() || c == '_');
    let matches = |name: &str| rest.strip_prefix(name).is_some_and(ends);
    // 名稱可以含 `-`；`$a-b` 同時符合 `a` 與 `a-b` 時取較長者。
    let (index, name) = names.arguments.iter().enumerate().filter(|(_, n)| matches(n)).max_by_key(|(_, n)| n.len())?;
    Some((1 + name.len(), Slot::Index(index)))
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/arguments.rs`（6 處，用 Edit）

1. 舊：
```
//! - 沒有對應參數的索引占位符
```
新：
```
//! - frontmatter `arguments` 宣告的名稱：`$issue` 等同它的順序對應的 `$N`（FR-302-09）。
//! - `${CLAUDE_SKILL_DIR}`：技能目錄（FR-302-08）。
//! - 沒有對應參數的索引占位符
```

2. 舊：
```
const ALL: &str
```
新：
```
mod slot;

pub(super) use slot::Names;
use slot::Slot;

const ALL: &str
```

3. 舊：
```
pub(super) fn expand(body: &str, args: &str) -> String {
```
新：
```
pub(super) fn expand(body: &str, args: &str, names: Names) -> String {
```

4. 舊：
```
let Some((len, index)) = placeholder(token) else
```
新：
```
let Some((len, slot)) = slot::find(token, names) else
```

5. 舊：
```
        let value = match index {
            None => Some(args),
            Some(i) => words.get(i).map(String::as_str),
        };
```
新：
```
        let value = match slot {
            Slot::All => Some(args),
            Slot::Index(i) => words.get(i).map(String::as_str),
            Slot::Variable(value) => Some(value),
        };
```

6. 舊：
```
            used = true;
```
新：
```
            used |= !matches!(slot, Slot::Variable(_));
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill/arguments/tests.rs`（1 處，用 Edit）

1. 舊：
```
use super::expand;
```
新：
```
use super::Names;

fn expand(body: &str, args: &str) -> String {
    super::expand(body, args, Names::default())
}

/// AC-302-10（S15、S16）：具名參數與變數。
#[test]
fn named_arguments_and_variables() {
    let arguments = ["issue", "a", "a-b"].map(String::from);
    let names = Names { arguments: &arguments, variables: &[("CLAUDE_SKILL_DIR", "/s/$0")] };
    let cases = [
        ("$issue/$a/$a-b", "12 dev x", "12/dev/x"),
        ("$issue-$a.", "12 dev", "12-dev."),
        ("$issues $issue_ $a $0", "12", "$issues $issue_ $a 12"),
        ("${CLAUDE_SKILL_DIR}/r $0", "12", "/s/$0/r 12"),
        ("$HOME ${HOME} ${issue} ${ $issue", "12", "$HOME ${HOME} ${issue} ${ 12"),
        ("$issue", "'$a' b", "$a"),
    ];
    for (body, args, want) in cases {
        assert_eq!(super::expand(body, args, names), want, "{body} / {args}");
    }
    // 變數不算收到參數，仍要附加參數。
    let appended = super::expand("${CLAUDE_SKILL_DIR}", "x", names);
    assert!(appended.starts_with("/s/$0") && appended.ends_with("ARGUMENTS: x"), "{appended}");
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/skill.rs`（1 處，用 Edit）

1. 舊：
```
        let body = arguments::expand(&call.skill.body, &call.args);
```
新：
```
        let dir = call.skill.dir.to_string_lossy();
        let names = arguments::Names { arguments: &call.skill.arguments, variables: &[("CLAUDE_SKILL_DIR", &dir)] };
        let body = arguments::expand(&call.skill.body, &call.args, names);
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/skill_catalog/mod.rs`（1 處，用 Edit）

1. 舊：
```
    /// `skillOverrides` 的效果
```
新：
```
    /// frontmatter `arguments`：具名參數，依序對應（FR-302-09）。
    pub arguments: Vec<String>,
    /// `skillOverrides` 的效果
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/skill_catalog/sources.rs`（1 處，用 Edit）

1. 舊：
```
        allowed_tools: parsed.allowed_tools,
```
新：
```
        allowed_tools: parsed.allowed_tools,
        arguments: parsed.arguments,
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/skill_catalog/frontmatter.rs`（3 處，用 Edit）

1. 舊：
```
    pub allowed_tools: Vec<String>,
```
新：
```
    pub allowed_tools: Vec<String>,
    pub arguments: Vec<String>,
```

2. 舊：
```
.map(tool_list).unwrap_or_default(),
```
新：
```
.map(tool_list).unwrap_or_default(),
        arguments: map.get("arguments").map(name_list).unwrap_or_default(),
```

3. 舊：
```
fn tool_list(
```
新：
```
/// YAML 清單，或以空白分隔的文字。
fn name_list(v: &Value) -> Vec<String> {
    match v {
        Value::Sequence(items) => items.iter().filter_map(scalar).filter(|s| !s.is_empty()).collect(),
        other => scalar(other).map(|s| s.split_whitespace().map(str::to_string).collect()).unwrap_or_default(),
    }
}

fn tool_list(
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/skill_catalog/frontmatter/tests.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn broken_frontmatter
```
新：
```
/// FR-302-09：清單與空白分隔兩種寫法。
#[test]
fn reads_argument_names() {
    for value in ["[issue, branch]", "issue branch"] {
        let content = ["---", &format!("arguments: {value}"), "---", "x"].join(&char::from(10).to_string());
        assert_eq!(parse(&content).unwrap().arguments, ["issue", "branch"], "{value}");
    }
    assert!(parse("x").unwrap().arguments.is_empty());
}

#[test]
fn broken_frontmatter
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d103_skill_tool.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn ac_291_10_appends
```
新：
```
/// SA-331（AC-302-10 S15、S16）：具名參數與技能目錄。
#[test]
fn ac_302_10_expands_named_arguments_and_the_skill_directory() {
    let env = Env::new();
    let lines = ["---", "description: d", "arguments: [issue, branch]", "---", "Fix $issue on $branch in ${CLAUDE_SKILL_DIR} $HOME"];
    let dir = env.project_skill("fix", &lines.join(&char::from(10).to_string()));
    let (_, _, follow) = env.call(&[], "fix", "12 dev");
    assert_eq!(follow.len(), 1);
    assert!(follow[0].ends_with(&format!("Fix 12 on dev in {} $HOME", dir.display())), "{follow:?}");
}

#[test]
fn ac_291_10_appends
```

## 步驟 10：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e '$_ .= $/ . q{技能內文可以使用參數：`$ARGUMENTS` 是全部參數，`$0`、`$1` 依順序對應（從 0 起，含空白的參數加引號）。frontmatter 寫 `arguments: [issue, branch]` 時，也可以用 `$issue`、`$branch`。`${CLAUDE_SKILL_DIR}` 換成技能目錄。沒有對應參數的寫法保留原文。} . $/ if index($_, q{描述取自 frontmatter 的 `description`，後面接})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd diff --stat docs/usage.md`，應為 新增 1 段。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 11：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd status --short`（應為 9 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd commit -m 'SA-331: 技能支援具名參數與技能目錄變數（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-ommd show --stat HEAD`（應為 10 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-331-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 711b03072870fd976aaa3740ac40c0c994abc11b

第 4 項原始輸出：

status --short：(無輸出，已淨)

show --stat HEAD：
commit 711b03072870fd976aaa3740ac40c0c994abc11b
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 14:09:41 2026 +0800

    SA-331: 技能支援具名參數與技能目錄變數（試跑）

 docs/usage.md                                      |  2 ++
 .../src/skill_catalog/frontmatter.rs               | 10 ++++++
 .../src/skill_catalog/frontmatter/tests.rs         | 10 ++++++
 .../oh-my-moda-agent/src/skill_catalog/mod.rs      | 2 ++
 .../oh-my-moda-agent/src/skill_catalog/sources.rs  | 1 +
 .../crates/oh-my-moda-agent/src/tool/skill.rs      | 4 ++-
 .../oh-my-moda-agent/src/tool/skill/arguments.rs   | 20 +++++++----
 .../src/tool/skill/arguments/slot.rs               | 40 ++++++++++++++++++++++
 .../src/tool/skill/arguments/tests.rs              | 27 +++++++++++++++-
 .../crates/oh-my-moda-cli/tests/d103_skill_tool.rs | 11 ++++++
 10 files changed, 119 insertions(+), 8 deletions(-)

測試：未跑測試
