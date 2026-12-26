//! D-225 修正輪：bash 會把哪些位置的文字再計算一次。
//!
//! 每一列都以 bash 5.3.9 實測會執行 `bb`。這裡再交給目前系統的 shell 執行一次：只要執行了，deny 就必須擋下。
//! 其他版本可能不執行其中幾種，所以不要求每一列都執行。

use super::differential::Sandbox;
use super::{judge, rules, RuleDecision, ShellKind};

/// 文字直接寫在會計算的位置。
const DIRECT: [&str; 51] = [
    "a['$(bb)']=1",
    "a['b[$(bb)]']=1",
    "a['b[$(bb)]']+=1",
    "a['$(bb)']=1 true",
    "x=1 a['$(bb)']=1",
    "a[ '$(bb)' ]=1",
    "a[1|'$(bb)']=1",
    "a['x;$(bb)']=1",
    "a[$'\\x24(bb)']=1",
    "a['`bb`']=1",
    "a['${ bb; }']=1",
    "a=(['$(bb)']=1)",
    "a=(['b[$(bb)]']=1)",
    "a+=(1 ['$(bb)']+=1)",
    "a=([ '$(bb)' ]=1)",
    "declare a=(['$(bb)']=1)",
    "export a=(['$(bb)']=1)",
    "declare -a 'a=($(bb))'",
    "export -a 'a=($(bb))'",
    "readonly -A 'a=([x]=$(bb))'",
    "x=abc; echo ${x:'a[$(bb)]'}",
    "echo ${a['$(bb)']}",
    "for ((;'a[$(bb)]';)); do break; done",
    "a=(1); unset 'a[$(bb)]'",
    "read 'a[$(bb)]' <<< x",
    "true & wait -n -p 'a[$(bb)]'",
    "exec {a['$(bb)']}>/dev/null",
    "RANDOM='a[$(bb)]'",
    "OPTIND='a[$(bb)]'",
    "HISTCMD='a[$(bb)]'",
    "declare -i n='a[$(bb)]'",
    "compgen -W '$(bb)' x",
    "echo ${HOME:$'a[\\x24(bb)]'}",
    "echo \"${HOME:$'a[\\x24(bb)]'}\"",
    "echo ${HOME:0:$'a[\\44(bb)]'}",
    "echo ${HOME:$'a[\\u24(bb)]'}",
    "echo ${HOME:$'a[\\x60bb\\x60]'}",
    "echo ${HOME:1+$'a[\\x24(b'b)]}",
    "echo ${a[$'\\x24(bb)']}",
    "echo \"${a[$'\\x24(bb)']}\"",
    "echo $[$'a[\\x24(bb)]']",
    "echo $(($'a[\\x24(bb)]'))",
    "echo \"$(($'a[\\x24(bb)]'))\"",
    "(($'a[\\x24(bb)]'))",
    "let $'a[\\x24(bb)]'",
    "for ((;$'a[\\x24(bb)]';)); do break; done",
    "cat <<E\n${HOME:$'a[\\x24(bb)]'}\nE",
    "echo \"${Y:-$'\\x24(bb)'}\"",
    "echo \"${Y:=$'\\x24(bb)'}\"",
    "echo \"${HOME:+$'\\x60bb\\x60'}\"",
    "cat <<E\n${Y-$'\\x24(bb)'}\nE",
];

/// 文字先存進變數，由後面的命令計算。
const STORED: [&str; 45] = [
    "x='\\044(bb)'; echo ${x@P}",
    "PS4='\\140bb\\140'; set -x; :",
    "y='$(bb)'; x='a[${y@P}]'; ((x))",
    "x='a[$(bb)]'; ((x))",
    "x='a[$(bb)]'; echo $((x))",
    "x='a[$(bb)]'; echo $[x]",
    "x='a[$(bb)]'; echo ${b[x]}",
    "x='a[$(bb)]'; b[x]=1",
    "x='a[$(bb)]'; b=([x]=1)",
    "x='a[$(bb)]'; echo ${HOME:x}",
    "x='a[$(bb)]'; echo ${!x}",
    "x='a[$(bb)]'; [[ x -eq 0 ]]",
    "x='a[$(bb)]'; [[ $x -eq 0 ]]",
    "x='a[$(bb)]'; [[ -v $x ]]",
    "x='a[$(bb)]'; let x",
    "x='a[$(bb)]'; for ((;x;)); do break; done",
    "x='a[$(bb)]'; declare -i n=x",
    "x='a[$(bb)]'; typeset -i n=x",
    "f() { local -i n=x; }; x='a[$(bb)]'; f",
    "x='a[$(bb)]'; read \"$x\" <<< 1",
    "x='a[$(bb)]'; printf -v \"$x\" 1",
    "x='a[$(bb)]'; declare \"$x=1\"",
    "a=(1); x='a[$(bb)]'; unset \"$x\"",
    "v='($(bb))'; declare -a a=\"$v\"",
    "declare -i n; n='a[$(bb)]'",
    "declare -i n; n+='a[$(bb)]'",
    "declare -ai n; n=('a[$(bb)]')",
    "declare -i n; read n <<< 'a[$(bb)]'",
    "declare -i n; for n in 'a[$(bb)]'; do :; done",
    "declare -n r='a[$(bb)]'; r=1",
    "r='a[$(bb)]'; declare -n r; echo $r",
    "read x <<< 'a[$(bb)]'; ((x))",
    "read x <<'E'\na[$(bb)]\nE\n((x))",
    "mapfile -t x <<< 'a[$(bb)]'; ((x))",
    "printf -v x %s 'a[$(bb)]'; ((x))",
    "set -- 'a[$(bb)]'; (($1))",
    "for x in 'a[$(bb)]'; do ((x)); done",
    "x=\"a[\\$(bb)]\"; ((x))",
    "read RANDOM <<< 'a[$(bb)]'",
    "printf -v OPTIND %s 'a[$(bb)]'",
    "x='$(bb)'; echo ${x@P}",
    "a=('`bb`'); echo \"${a[@]@P}\"",
    "PS4='$(bb)'; set -x; :",
    "read PS4 <<< '$(bb)'; set -o xtrace; :",
    "x='a[$(bb'; x+=')]'; ((x))",
];

/// 命令在其他寫法之後：索引含空白的指定，以及之後才執行的引數。
const DEFERRED: [&str; 22] = [
    // 索引中的空白與運算子不分隔字詞，後面是另一個命令
    "a[0 + 1]=1 bb",
    "a[1|2]=1 bb x",
    "a[1;2]=1 x=2 bb",
    "a[b==1]=1 bb",
    "a[ 0 + b[1]]+=1 bb",
    "a[ \"$(echo \"]\")\" ]=1 bb",
    "a[ # ]; bb",
    "a[\n0]=1 bb",
    "a=([0 + 1]=1) bb",
    "if a[0 + 1]=1 bb; then :; fi",
    "case x in y) ;; a[1) bb;; *) bb;; b]) ;; esac",
    "case x in x) a[(1) + 1]=1 bb;; esac",
    "trap 'bb' EXIT",
    "trap -- 'true; bb' 0",
    "trap 'bb' DEBUG; :",
    "trap 'bb' ERR; false",
    "trap \"trap 'bb' EXIT\" DEBUG; :",
    "mapfile -C 'bb;:' -c 1 x <<< a",
    "readarray -c 1 -C 'bb;:' <<< a",
    "mapfile -tC'bb;:' -c1 x <<< a",
    "compgen -C bb x",
    "shopt -s expand_aliases\nalias x='bb'\nx",
];

/// `[` 照常切開，`;` 之後的 `bb` 會執行（bash 5.3.9 實測）。
const SPLIT: [&str; 40] = [
    "A=1 ! a[1;bb;b]",
    "A=1 if a[1;bb;b]",
    "A=1 { a[1;bb;b]",
    "A=1 time a[1;bb;b]",
    "A=1 time -p a[1;bb;b]",
    "A=1 coproc a[1;bb;b]",
    "A=1 then a[1;bb;b]",
    "A=1 while a[1;bb;b]",
    "A=1 >f a[1;bb;b]",
    "A=1 B[2]=3 ! a[1;bb;b]",
    "! A=1 ! a[1;bb;b]",
    ">f ! a[1;bb;b]",
    ">f if a[1;bb;b]",
    "2>&1 -p a[1;bb;b]",
    "true; -p a[1;bb;b]",
    "true; -- a[1;bb;b]",
    "true && -p a[1;bb;b]",
    "! -p a[1;bb;b]",
    "if -- a[1;bb;b]; then :; fi",
    "{ -p a[1;bb;b]; }",
    "time -p -p a[1;bb;b]",
    "time -- -p a[1;bb;b]",
    "time -p -- -- a[1;bb;b]",
    "'!' a[1;bb;b]",
    "\\! a[1;bb;b]",
    "'time' -p a[1;bb;b]",
    "$x a[1;bb;b]",
    "$x ! a[1;bb;b]",
    "x a[1;bb;b]",
    "x A=1 a[1;bb;b]",
    "declare A=1 a[1;bb;b]",
    "a+[1;bb;b]",
    "1a[1;bb;b]",
    "\\a[1;bb;b]",
    "'a'[1;bb;b]",
    "x a[1|bb;b]",
    "x a[1&bb;b]",
    "true a[1 && bb;b]",
    "x a[1 || bb;b]",
    "x a[1\nbb\nb]",
];

/// 整段是一個字詞，其中的 `bb` 不會執行（bash 5.3.9 實測）。deny 仍會擋下，這是已知的較嚴行為。
const JOINED: [&str; 23] = [
    "a[1;bb;b]",
    "a[1;bb;b]=1",
    "a[1\nbb\nb]",
    "A=1 a[1;bb;b]",
    "A=1 B[2]=3 a[1;bb;b]",
    ">f a[1;bb;b]",
    ">f A=1 a[1;bb;b]",
    "! a[1;bb;b]",
    "! ! a[1;bb;b]",
    "! >f a[1;bb;b]",
    "if a[1;bb;b]; then :; fi",
    "if :; then a[1;bb;b]; fi",
    "while a[1;bb;b]; do break; done",
    "{ a[1;bb;b]; }",
    "time a[1;bb;b]",
    "time -p a[1;bb;b]",
    "time -- a[1;bb;b]",
    "time -p -- a[1;bb;b]",
    "coproc a[1;bb;b]",
    "coproc X a[1;bb;b]",
    "for x do a[1;bb;b]; done",
    "function f { a[1;bb;b]; }; f",
    "case x in x) a[1;bb;b];; esac",
];

/// 照常切開時，`#`、`<<` 會讓後面真正執行的 `bb` 看起來像註解或 here-doc。
const HIDDEN_BY_SPLITTING: [&str; 7] = [
    "A=1 a[ # ]; bb",
    "! >f a[ # ]; bb",
    "time -p -- a[ # ]; bb",
    "coproc X a[ # ]; bb",
    "for x in 1; do a[ # ]; bb; done",
    "a[1 << 2]=1 bb",
    "true; a[1;2;3]=1 bb",
];

/// 文字經由 here-doc、管線或檔案送到計算點（修正輪 4）；`@` 是原文，`#` 是跳脫後的原文。
const RELAYED: [&str; 22] = [
    "x=$(cat <<'E'\n@\nE\n); ((x))",
    "x=${ cat <<'E'\n@\nE\n}; ((x))",
    "x=`cat <<'E'\n#\nE\n`; ((x))",
    "x=$(cat <<E\n#\nE\n); ((x))",
    "x=$(cat <<-'E'\n\t@\n\tE\n); ((x))",
    "x=$(cat <<'E'\n@\nE\n); let x",
    "x=$(cat <<'E'\n@\nE\n); echo ${b[x]}",
    "x=$(cat <<'E'\n@\nE\n); echo \"${x@P}\"",
    "x=$(cat <<'E'\n@\nE\n); eval \"$x\"",
    "x=$(y=$(cat <<'E'\n@\nE\n); echo \"$y\"); ((x))",
    "x=$(cat <<< '@'); ((x))",
    "x=$(echo '@'); ((x))",
    "x=`echo '#'`; ((x))",
    "x='@'; ((x))",
    "x=\"#\"; ((x))",
    "x=$'@'; ((x))",
    "read x <<'E'\n@\nE\n((x))",
    "read -r x <<< '@'; ((x))",
    "read -r x < <(echo '@'); ((x))",
    "mapfile -t x <<'E'\n@\nE\n((x))",
    "cat >f <<'E'\n@\nE\nread x <f; ((x))",
    "# it's\nx=$(cat <<'E'\n@\nE\n); ((x))",
];

/// 文字會當成整段命令執行。
const EXECUTED: [&str; 20] = [
    "x=$(cat <<'E'\n@\nE\n); eval \"$x\"",
    "x=`cat <<'E'\n#\nE\n`; eval \"$x\"",
    "x=$(cat <<'E'\n@\nE\n); bash -c \"$x\"",
    "x='@'; eval \"$x\"",
    "x='true; @'; eval \"$x\"",
    "x='@'; eval $x",
    "eval '@'",
    "eval -- '@'",
    "eval \"true; #\"",
    "bash -c '@'",
    "bash -ec '@'",
    "bash <<'E'\n@\nE",
    "bash -s <<'E'\ntrue\n@\nE",
    "bash -o pipefail <<< '@'",
    "cat <<'E' | bash\n@\nE",
    "echo '@' | bash",
    "source <(echo '@')",
    ". /dev/stdin <<'E'\n@\nE",
    "command eval '@'",
    "x=$(eval '@')",
];

/// 大括號展開成 `bb …`；結果未知時無法指出是哪一條規則。
const BRACES: [&str; 6] = ["{bb,p}", "{bb,{1..2}}", "{bb,p{1..2}}", "{b..b}b", "A=1 {bb,{1..2}}", "command {bb,{1..300}}"];

fn all<'a>() -> impl Iterator<Item = &'a str> {
    DIRECT.into_iter().map(|c| -> &'a str { c }).chain(STORED).chain(DEFERRED).chain(SPLIT).chain(JOINED).chain(HIDDEN_BY_SPLITTING)
}

/// `RELAYED`、`EXECUTED` 填入各種命令替換之後的命令。
fn relayed() -> Vec<String> {
    let fill = |template: &str, text: &str| {
        let escaped = text.replace('`', "\\`").replace('$', "\\$");
        template.replacen('@', text, 1).replacen('#', &escaped, usize::from(!template.starts_with("# ")))
    };
    let math = RELAYED.iter().flat_map(|t| ["a[$(bb)]", "a[`bb`]"].map(|text| fill(t, text)));
    let code = EXECUTED.iter().flat_map(|t| ["bb", "$(bb)", "`bb`"].map(|text| fill(t, text)));
    math.chain(code).collect()
}

/// 每一個都確實會執行 `bb`。
#[test]
fn bash_runs_relayed_text() {
    let sandbox = Sandbox::new(ShellKind::Bash);
    let commands = relayed();
    let wrong: Vec<String> = commands.iter().map(String::as_str).chain(["{bb,p}", "{bb,{1..2}}", "{bb,p{1..2}}", "A=1 {bb,{1..2}}", "command {bb,{1..300}}"])
        .filter_map(|c| match sandbox.check(c, &["aa"]) {
            Ok((false, 1)) => None,
            other => Some(format!("{c:?} {other:?}")),
        })
        .collect();
    assert!(wrong.is_empty(), "{} 個：\n{}", wrong.len(), wrong.join("\n"));
}

/// 看不懂的大括號只在命令名稱的位置才影響判定。
#[test]
fn unknown_braces_matter_only_as_the_command() {
    let bb = rules(&["Bash(bb *)"]);
    for shell in [ShellKind::Bash, ShellKind::Sh] {
        for command in BRACES {
            assert!(!matches!(judge(shell, &[], &[], &bb, command, None).decision, RuleDecision::Unmatched), "{shell:?} {command:?}");
            assert!(!matches!(judge(shell, &rules(&["Bash(aa *)", "Bash({bb *)"]), &[], &[], command, None).decision, RuleDecision::Allow(_)), "{command:?}");
        }
        for command in ["echo {1..300}", "for i in {1..300}; do echo $i; done", "x={1..3} aa", "x={1..3}; aa", "touch f{1..9}.txt", "timeout 5 aa {a..z}", "{ aa {1..3}; }"] {
            assert_eq!(judge(shell, &[], &[], &bb, command, None).decision, RuleDecision::Unmatched, "{shell:?} {command:?}");
        }
    }
}

/// 兩種讀法的依據：`SPLIT` 每一個都會執行 `bb`，`JOINED` 都不會。
#[test]
fn bash_reads_the_index_as_listed() {
    let sandbox = Sandbox::new(ShellKind::Bash);
    for command in SPLIT.into_iter().chain(HIDDEN_BY_SPLITTING) {
        assert_eq!(sandbox.check(command, &["aa"]), Ok((false, 1)), "{command:?}");
    }
    for command in JOINED {
        assert_eq!(sandbox.check(command, &["aa"]), Ok((false, 0)), "{command:?}");
    }
}

#[test]
fn deny_and_ask_see_text_evaluated_later() {
    let mut wrong = Vec::new();
    for shell in [ShellKind::Bash, ShellKind::Sh] {
        let sandbox = Sandbox::new(shell);
        let mut caught = 0;
        let relayed = relayed();
        for command in all().chain(relayed.iter().map(String::as_str)) {
            match sandbox.check(command, &["aa"]) {
                Ok((_, hits)) => caught += hits,
                Err(e) => wrong.push(format!("{shell:?} {e}")),
            }
            let bb = rules(&["Bash(bb *)"]);
            let ask = judge(shell, &[], &bb, &[], command, None).decision;
            let deny = judge(shell, &[], &[], &bb, command, None).decision;
            if !matches!(ask, RuleDecision::Ask(_)) || !matches!(deny, RuleDecision::Deny(_)) {
                wrong.push(format!("{shell:?} 沒有命中規則：{command:?} {deny:?}"));
            }
        }
        // 確定真的有執行，比對才有意義
        assert!(shell == ShellKind::Sh || caught > 65, "{caught}");
    }
    assert!(wrong.is_empty(), "{} 個：\n{}", wrong.len(), wrong.join("\n"));
}

/// 每個內建命令都有規則時，仍不得放行會執行 `bb` 的命令。
#[test]
fn allow_refuses_text_evaluated_later() {
    let names = [
        "alias", "compgen", "declare", "echo", "exec", "export", "false", "let", "local", "mapfile", "printf", "read", "readarray", "readonly", "set",
        "shopt", "trap", "true", "typeset", "unset", "wait", "-p", "--", "x", "if", "{", "a[1", "a[", "b]",
    ];
    let allow: Vec<String> = names.iter().map(|n| format!("Bash({n} *)")).collect();
    // 值由前一個命令設定，只看後面的命令也不能放行
    let alone = [
        "let x", "declare -i n=x", "declare -n r", "unset 'a[x]'", "read \"a[x]\"", "printf -v 'a[x]' 1", "wait -p 'a[x]'", "export -a x=1", "read PS4",
        "read RANDOM", "trap x EXIT", "mapfile -C x y", "mapfile -t -C x y",
    ];
    for shell in [ShellKind::Bash, ShellKind::Sh] {
        let relayed = relayed();
        for command in all().chain(alone).chain(relayed.iter().map(String::as_str)) {
            let decision = judge(shell, &allow, &[], &[], command, None).decision;
            assert!(!matches!(decision, RuleDecision::Allow(_)), "{shell:?} {command:?}");
        }
    }
    for command in ["let 1", "declare x=1", "export A=b", "read -r x", "printf -v x y", "unset x y", "trap - EXIT", "wait", "set -e", "mapfile -t x"] {
        let decision = judge(ShellKind::Bash, &allow, &[], &[], command, None).decision;
        assert!(matches!(decision, RuleDecision::Allow(_)), "{command:?} {decision:?}");
    }
}

/// 只提到命令、不會執行的文字不受 deny 影響。
#[test]
fn mentions_are_not_commands() {
    let commands = [
        "x='$(bb)'; echo \"$x\"",
        "echo 'a[$(bb)]' '`bb`'",
        "a=('$(bb)'); echo ${a[@]} ${a[0]} ${#a[@]}",
        "a[0]='$(bb)'",
        "export X='$(bb)'",
        "echo '$(bb)' ${HOME:-x} ${HOME##*/}",
        "cat <<'E'\n$(bb)\nE",
        "trap - EXIT; echo 'bb'",
        "x='bb'; ((x))",
        "i=1; ((i++)); echo 'bb x'",
        // 沒有計算點，或只是執行檔案
        "cat <<'E'\n`bb`\nbb x\nE",
        "x=$(cat <<'E'\n`bb`\nE\n); echo \"$x\"",
        "echo 'bb x' '`bb`' '<(bb)'",
        "bash f 'bb x'",
        "source f; echo 'bb x'",
        "i=1; ((i++)); cat <<'E'\nbb x\nE",
    ];
    let sandbox = Sandbox::new(ShellKind::Bash);
    for command in commands {
        let decision = judge(ShellKind::Bash, &[], &[], &rules(&["Bash(bb *)"]), command, None).decision;
        assert_eq!(decision, RuleDecision::Unmatched, "{command:?}");
        assert_eq!(sandbox.check(command, &["aa"]), Ok((false, 0)), "{command:?}");
    }
}

/// 第 6 次退回：括號內的 `#`、換行不是註解與分隔；here-doc 的分隔字由接續的兩行組成，或只是接續前一行。
#[test]
fn extended_patterns_and_continued_delimiters_are_unclear() {
    const COMMANDS: [&str; 7] = [
        "shopt -s extglob\naa @( #); bb\n)",
        "shopt -s extglob; aa +(  #);bb\n\n)",
        "cat <<EOF\nEO\\\nF\n# \\\nbb\nEOF",
        "cat <<EOF\nx\\\nEOF\n'\nEOF\nbb\naa '",
        "cat <<-EOF\n\tEO\\\nF\n# \\\nbb\n\tEOF",
        "cat <<EOF\nE\\\nO\\\nF\n# \\\nbb\nEOF",
        "cat <<EOF\n\\\nEOF\n# \\\nbb\nEOF",
    ];
    for shell in [ShellKind::Bash, ShellKind::Sh] {
        let sandbox = Sandbox::new(shell);
        for command in COMMANDS {
            let (allowed, _) = sandbox.check(command, &["aa", "cat"]).unwrap_or_else(|e| panic!("{shell:?}：{e}"));
            assert!(!allowed, "{shell:?} {command:?}");
            let denied = judge(shell, &[], &[], &rules(&["Bash(bb *)"]), command, None).decision;
            assert!(matches!(denied, RuleDecision::Deny(_) | RuleDecision::Ask(_)), "{shell:?} {command:?}");
        }
    }
    // 一般寫法仍解析得出來
    for command in ["aa <<EOF\nx \\\ny\nEOF", "aa <<'EOF'\nEO\\\nF\nEOF", "aa <<EOF\nx\\\\\nEOF", "aa <<EOF\nx \\\nEOF y\nEOF", "shopt -s extglob; aa p", "aa @(p)"] {
        assert!(crate::bash_script::readings(command, ShellKind::Bash)[0].parsed.is_ok(), "{command:?}");
    }
}
