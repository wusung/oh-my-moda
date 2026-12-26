//! `${…}` 的結尾在哪裡（D-225 修正輪 5）：bash、`bash --posix` 與 dash 的讀法不同，解析器分不清楚時視為看不懂。
//!
//! 每一個命令都交給三種 shell 執行；只要有一種執行了 `mm`，deny 與受保護路徑就必須看得到。

use super::batch::{has, Batch};
use super::characters::{BASH, DASH, POSIX};
use super::{judge, rules, RuleDecision, ShellKind};
use crate::permission::protected::visited;

/// 修正輪 5 的實測表；bash 5.3.9 都會執行 `mm`。
const QUOTES: [&str; 11] = [
    "echo \"${HOME:-'\"'}\"; mm; echo \"'\"'}\" # '",
    "echo \"${NOPE:-'\"'}\"; mm; echo \"'\"'}\" # '",
    "echo \"${NOPE:='\"'}\"; mm; echo \"'\"'}\" # '",
    "echo \"${HOME#'\"'}\"; mm; echo \"'\"'}\" # '",
    "echo \"${HOME/'\"'/x}\"; mm; echo \"'\"'/x}\" # '",
    "echo \"${NOPE:-'}'}\"; mm; echo \"'}\" # '",
    "echo <<E\n${NOPE:-'\"'}\nE\nmm\necho <<E\n'\"'}\nE",
    "echo \"${NOPE:-'$(mm)'}\"",
    "read x <<E\n${NOPE:-'$(mm)'}\nE",
    "echo \"${NOPE:-'`mm`'}\"",
    "echo \"${HOME:-'\"'}\"\nmm\n}\"",
];

/// 字元測試找到的其他類別。每一個至少有一種 shell 會執行 `mm`。
const FOUND: [&str; 12] = [
    // 舊的 `$[…]`：找 `]` 時不略過 `${…}`
    "a $[$[$[$[${X:-]$()}]]]&mm\n)}]]]",
    "a \"\"$[${X/x=${ <<E\nE\n}]&mm\nE\n}]",
    // `$((` 其實是命令替換，或其中的 `${` 沒有結尾
    "$(($(($((${X#}))))\nmm;)<<'E')\nE\n",
    "a $((${X))\nmm\n}))",
    "((''(('(('${X}))))\nmm\n}))))",
    // `${` 內的 `<(` 不影響結尾
    "a ${X<((${X${X(${X)}))}|mm\n)}))}",
    // POSIX 模式：雙引號內的 `$'`
    "a \"${Y:?$'${X:-}\" & mm & a \"}\" # \"",
    // dash 把引號或 `}` 當成運算子
    "a ${X:'\"'\"} & mm & a \"} # \"",
    "a \"${@:}$'\\\"\"'\"}\"\nmm\n'\"'}\" # '",
    // dash 沒有 `${ 命令; }`
    "a [[eval ${X:-${X:-${ [[} ]];}} ]]&mm;  ]];}} ]]",
    // `$'…'` 寫成的指令名稱與變數指定
    "$'mm' x",
    "x=$'$'x= mm\n",
];

fn hidden_from(kind: ShellKind, command: &str) -> bool {
    let decision = judge(kind, &[], &[], &rules(&["Bash(mm *)"]), command, None).decision;
    !matches!(decision, RuleDecision::Deny(_) | RuleDecision::Ask(_)) || !visited(command, kind).iter().any(|name| name == "mm")
}

#[test]
fn commands_after_quoted_braces_are_seen() {
    let commands: Vec<String> = QUOTES.iter().chain(&FOUND).map(|c| c.to_string()).collect();
    for command in &commands {
        assert!(!hidden_from(ShellKind::Sh, command), "{command:?}");
    }
    let batch = Batch::new();
    let mut ran = vec![false; commands.len()];
    for shell in [&BASH[..], &POSIX, &DASH].into_iter().filter(|shell| has(shell[0])) {
        // 兩次的 `X` 分別是未設定與有值
        let twice: Vec<String> = commands.iter().flat_map(|c| [c.clone(), c.clone()]).collect();
        for (i, executed) in batch.run(shell, &twice).into_iter().enumerate() {
            ran[i / 2] |= executed;
            assert!(!executed || shell[0] != BASH[0] || !hidden_from(ShellKind::Bash, &commands[i / 2]), "{shell:?} {:?}", commands[i / 2]);
        }
    }
    // 其他版本的 shell 可能少執行幾個
    assert!(ran.iter().filter(|r| **r).count() > commands.len() / 2, "{ran:?}");
}

/// 常用寫法照常解析：沒有命中時不得因為看不懂而詢問。
#[test]
fn common_braces_are_understood() {
    let commands = [
        "a \"${X:-預設}\"",
        "a \"${X:-it's}\"",
        "a \"${X:-\"a b\"}\"",
        "a \"${X:-'a b'}\"",
        "a \"${X:-}\" \"${X-}\" \"${X:+x}\"",
        "a \"${X%.*}\" \"${X##*/}\" \"${X%%:*}\" \"${X#*:}\"",
        "a ${X%.*} ${X#*:} ${#X} ${!X} ${X#\\#}",
        "a \"${X//\\//_}\" \"${X// /_}\" \"${X/a/b}\"",
        "a \"${X//'/'/_}\"",
        "a \"${X//$'\\n'/ }\"",
        "a \"${1:?用法：a <檔案>}\"",
        "a \"${X:0:3}\" \"${X[@]}\" \"${#X[@]}\"",
        "a \"${X:-$(b)}\" \"${X:-${Y:-c}}\"",
        "a <<E\n${X:-預設} ${X:-it's}\nE",
        "a <<E\n\"${X:-x}\" ${X%.*} it's\nE",
        "a $((1 + ${X:-0})) $[1 + 2]; ((X++))",
    ];
    for command in commands {
        for kind in [ShellKind::Bash, ShellKind::Sh] {
            let decision = judge(kind, &[], &[], &rules(&["Bash(mm *)"]), command, None).decision;
            assert_eq!(decision, RuleDecision::Unmatched, "{kind:?} {command:?}");
        }
    }
}

/// 結尾是單獨的反斜線，或在任何位置截斷：不當掉。
#[test]
fn truncated_commands_do_not_panic() {
    let whole = "a \"${X:-'\"'}\" $((1 + `b \\`c`)) $[a[1]] <<E >\\ {fd}<\\";
    let ends = (0..=whole.len()).filter(|i| whole.is_char_boundary(*i));
    for part in ends.flat_map(|i| [whole[..i].to_string(), format!("{}\\", &whole[..i]), whole[i..].to_string()]) {
        for kind in [ShellKind::Bash, ShellKind::Sh] {
            judge(kind, &rules(&["Bash(a *)"]), &[], &rules(&["Bash(mm *)"]), &part, None);
            visited(&part, kind);
        }
    }
}
