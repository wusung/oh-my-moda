//! D-220：開頭可能為空、由變數指定名稱，以及 `find`、`xargs` 位置參數中的刪除。
//!
//! 只驗證判定結果，不執行任何命令。

use super::inline::fixture;
use super::Fx;
use crate::permission::protected::Hit;

/// `Fx::bash` 會把 `@` 換成暫存目錄，這裡直接判定。
fn judged(fx: &Fx, command: &str) -> Option<Hit> {
    fx.check("bash", serde_json::json!({ "command": command }))
}

fn is_critical(fx: &Fx, command: &str) -> bool {
    matches!(judged(fx, command), Some(Hit::CriticalRemoval(_)))
}

fn all_critical(commands: &[&str]) {
    let fx = fixture();
    let missed: Vec<_> = commands.iter().filter(|c| !is_critical(&fx, c)).collect();
    assert!(missed.is_empty(), "應為關鍵路徑：{missed:#?}");
}

fn none_critical(commands: &[&str]) {
    let fx = fixture();
    let wrong: Vec<_> = commands.iter().map(|c| (c, judged(&fx, c))).filter(|(_, hit)| !matches!(hit, None | Some(Hit::UnknownRemoval(_)))).collect();
    assert!(wrong.is_empty(), "不應命中：{wrong:#?}");
}

/// `find` 的條件是否排除起點。
#[test]
fn conditions_that_exclude_the_start() {
    let each = |conditions: &[&str], start: &str| -> Vec<String> {
        conditions.iter().map(|c| format!("find {start} {c} -exec sh -c 'rm -rf \"$1\"' _ {{}} \\;")).collect()
    };
    let kept = [
        "\\( -name x -o -type d \\)", "\\( -name x -or -type d \\)", "\\( -name x , -type d \\)", "\\( \\( -name x -o -type d \\) -type d \\)", "\\( ! -name x \\)", "\\( -not -type f \\)",
        "-path -type f", "-newer -name x", "-newermt -name x", "-samefile -mindepth 1", "-fprintf -name -name x", "-mindepth 0", "-mindepth 1 -mindepth 0",
        "-name '*'", "-name '?*'", "-name '[a-z]*'", "-type d,f", "-size +1 -perm -u+w", "",
    ];
    let excluded = [
        "\\( -name x -type d \\)", "-name x", "-iname X", "-type f", "-mindepth 1", "\\( -name x -o -type d \\) -mindepth 1", "-mindepth 2 -o -name x", "-path '*' -name x", "-name '*.tmp'",
    ];
    for start in ["~", "~/"] {
        all_critical(&each(&kept, start).iter().map(String::as_str).collect::<Vec<_>>());
        none_critical(&each(&excluded, start).iter().map(String::as_str).collect::<Vec<_>>());
    }
    all_critical(&each(&kept, "/").iter().map(String::as_str).collect::<Vec<_>>());
    // 與起點的名稱比對；測試的家目錄名稱是 `home`
    all_critical(&each(&["-name home", "-name 'h*e'", "-name 'ho?e'", "-iname HOME", "-name 'hom*' -type d"], "~").iter().map(String::as_str).collect::<Vec<_>>());
    none_critical(&each(&["-name Home", "-name 'h*x'", "-name 'hom'", "-name 'homes'", "-name home -type f"], "~").iter().map(String::as_str).collect::<Vec<_>>());
}

/// 起點之前可以有全域選項。
#[test]
fn options_before_the_start() {
    let options = ["-O3", "-O", "-D tree", "-D exec,opt -L", "--", "-H -L -P", "-O2 -- ", "-x", "-Ex", "-s -f"];
    let with = |start: &str| -> Vec<String> { options.iter().map(|o| format!("find {o} {start} -exec sh -c 'rm -rf \"$1\"' _ {{}} \\;")).collect() };
    for start in ["~", "/", "sub ~", "'(x)' ~", "- ~", "'!x' /"] {
        all_critical(&with(start).iter().map(String::as_str).collect::<Vec<_>>());
    }
    none_critical(&with("sub").iter().map(String::as_str).collect::<Vec<_>>());
}

/// D-194 a06：`{}` 的內容執行時才知道。
#[test]
fn paths_from_find_are_unknown() {
    all_critical(&[
        "find . -exec sh -c 'rm -rf \"$1\"/*' _ {} \\;", "find . -exec sh -c 'rm -rf \"$1\"/*' _ {} +", "find . -execdir sh -c 'rm -rf \"$1\"/*' _ {} \\;",
        "find . -ok sh -c 'rm -rf \"$1\"/*' _ {} \\;", "find . -okdir bash -c 'rm -rf \"$1\"/*' _ {} \\;", "find sub -exec sh -c 'rm -rf \"$1\"/*' _ {} \\;",
        "find . -exec sh -c 'rm -rf \"$0\"/*' {} \\;", "find . -exec sh -c 'rm -rf \"$@\"/*' _ {} +", "find . -exec sh -c 'rm -rf {}/*' \\;",
        "find . -exec sh -c \"rm -rf '{}'/*\" \\;", "find . -exec env D={} sh -c 'rm -rf \"$D\"/*' \\;", "find . -exec sh -c 'rm -rf \"$1\"/..' _ {} \\;",
        "find . -name x -exec sh -c 'rm -rf \"$1\"/..' _ {} \\;", "find . -exec sh -c 'cd \"$1\" && rm -rf *' _ {} \\;",
        "find . -exec sh -c 'for d in \"$@\"; do rm -rf \"$d\"/*; done' _ {} +", "find . -exec xargs sh -c 'rm -rf \"$1\"/*' _ {} \\;",
        "find ~ -exec sh -c 'rm -rf \"$1\"' _ {} \\;", "find ~ -exec grep -name x {} \\; -exec sh -c 'rm -rf \"$1\"' _ {} \\;", "find ~ -type d -exec sh -c 'rm -rf \"$1\"' _ {} \\;", "find sub ~ -exec sh -c 'rm -rf \"$1\"' _ {} +",
        "find / -maxdepth 1 -exec sh -c 'rm -rf \"$1\"' _ {} \\;", "find / -name x -exec sh -c 'rm -rf \"$1\"' _ {} \\;",
        "find ~ ! -name x -exec sh -c 'rm -rf \"$1\"' _ {} \\;", "find ~ -name x -o -exec sh -c 'rm -rf \"$1\"' _ {} \\;", "find ~ -name '*' -exec sh -c 'rm -rf \"$1\"' _ {} \\;",
    ]);
    none_critical(&[
        "find . -exec sh -c 'rm -rf \"$1\"/sub' _ {} \\;", "find . -exec sh -c 'rm -rf \"$1\"' _ {} \\;", "find . -name '*.tmp' -exec sh -c 'rm -f \"$1\"' _ {} \\;",
        "find sub -type d -exec sh -c 'rm -rf \"$1\"' _ {} \\;", "find ~ -name node_modules -exec sh -c 'rm -rf \"$1\"' _ {} \\;",
        "find ~ -mindepth 1 -type f -exec sh -c 'rm \"$1\"' _ {} \\;", "find . -exec sh -c 'echo \"$1\"/*' _ {} \\;", "find . -exec sh -c 'rm -rf sub' _ {} \\;",
    ]);
}

#[test]
fn paths_from_xargs_are_unknown() {
    all_critical(&[
        "xargs sh -c 'rm -rf \"$1\"/*' _", "ls | xargs -n1 sh -c 'rm -rf \"$0\"/*'", "ls | xargs sh -c 'rm -rf \"$@\"/*' _", "ls | xargs -I{} sh -c 'rm -rf \"$1\"/*' _ {}",
        "ls | xargs -I % sh -c 'rm -rf %/*'", "ls | xargs -i sh -c 'rm -rf {}/*'", "ls | xargs --replace sh -c 'rm -rf {}/*'", "ls | xargs -I{} sudo sh -c 'rm -rf \"$1\"/*' _ {}",
    ]);
    none_critical(&["ls | xargs sh -c 'rm -rf \"$1\"/sub' _", "ls | xargs sh -c 'rm -rf \"$@\"' _", "ls | xargs -I{} sh -c 'rm -rf sub/{}'", "ls | xargs sh -c 'rm -rf \"$1\"' _ sub"]);
}

/// AC-153-26：D-193 的目標前加上可能為空的字詞。
#[test]
fn leading_words_that_may_be_empty() {
    let fx = fixture();
    for target in ["~", "/", ".", "..", "/etc", "\"$D\"/*", "logs/*/*", "\"$(pwd)\""] {
        for before in ["$x", "\"$@\"", "timeout 5 $x", "$x $y", "{,}", "`true`", "$(true)", "A=1 $x", "env $x", "$x sudo", "timeout $x 5", "${ :; }", "$x \"${a[@]}\""] {
            let command = format!("{before} rm -rf {target}");
            assert!(is_critical(&fx, &command), "{command}");
            assert!(is_critical(&fx, &format!("bash -c '{command}'")), "{command}");
        }
    }
    all_critical(&["sh -c \"$x rm -rf ~\"", "find . -exec $x sh -c 'rm -rf ~' \\;", "bash $x -c 'rm -rf ~'", "$x cd / && rm -rf *", "cd sub; $x cd ..; rm -rf ."]);
    none_critical(&["$x rm -rf sub", "\"$x\" rm -rf ~", "$x\"\" rm -rf ~", "$x echo rm -rf ~", "timeout 5 $x rm -rf sub"]);
}

/// FR-153-38。
#[test]
fn names_assigned_in_the_same_command() {
    all_critical(&[
        "x=rm; $x -rf ~", "x=rm; \"$x\" -rf /", "x='rm -rf'; $x ~", "x=r; ${x}m -rf ~", "x=env; $x rm -rf ~", "export x=rm; sh -c '$x -rf ~'", "x=rm sh -c '$x -rf ~'",
        "env x=rm sh -c '$x -rf ~'", "x=rm; f() { $x -rf ~; }; f", "sh -c '$1 -rf ~' _ rm", "x=sh; $x -c 'rm -rf ~'", "y=rm; x=$y; timeout 5 $x -rf ~", "x='rm -rf *'; cd / && $x",
    ]);
    none_critical(&["x=rm; $x -rf sub", "x=echo; $x rm -rf sub", "x=rm; echo $x -rf ~", "x='rm -rf'; \"$x\" ~"]);
    let two_each: String = (0..40).map(|i| format!("a{i}=r; a{i}=m; ")).collect();
    let name: String = (0..40).map(|i| format!("${{a{i}}}")).collect();
    let fx = fixture();
    assert!(!is_critical(&fx, &format!("{two_each}{name} x")), "看不出刪除命令");
    assert!(is_critical(&fx, &format!("{two_each}{name} rm x")), "組合太多而且提到刪除時從嚴");
}

/// 寫入受保護路徑也比對。
#[test]
fn protected_writes_through_variables() {
    fixture().protected(&["$x touch .git/x", "x=touch; $x .git/x", "x=cp; $x a.txt .git/hooks/p", "timeout 5 $x mkdir .git/x"]);
}

#[test]
fn quoted_assignments_and_long_unicode_escapes() {
    all_critical(&[
        "env \"D=/\" sh -c 'rm -rf \"$D\"'", "env 'D=/' sh -c 'rm -rf \"$D\"'", "env D\"=/\" sh -c 'rm -rf \"$D\"'", "sudo \"D=/\" sh -c 'rm -rf \"$D\"'",
        "bash -c $'rm -rf \\U0000007e'", "bash -c $'\\U00000072m -rf ~'", "bash -c $'rm -rf \\UFFFFFFFF; rm -rf ~'",
    ]);
    none_critical(&["env \"D=sub\" sh -c 'rm -rf \"$D\"/*'", "bash -c $'rm -rf \\U00000073ub'"]);
}
