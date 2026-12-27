//! D-220：REQ-153 FR-153-33～38 的 deny、ask 判定，只用公開的 `evaluate_rules`；只判定、不執行。
//! 寫法是否真的會執行內層命令，另以 bash 核對（`tests/d220_real_bash.rs`）。

use oh_my_moda_config::permission_rules::{evaluate_rules, RuleDecision};

fn rules(list: &[&str]) -> Vec<String> {
    list.iter().map(|r| r.to_string()).collect()
}

fn decide(deny: &str, command: &str) -> RuleDecision {
    evaluate_rules(&rules(&["Bash"]), &[], &rules(&[deny]), "Bash", Some(command))
}

/// 每一個都命中 deny `Bash(touch *)`；ask 的結果相同。
fn all_denied(commands: &[&str]) {
    let missed: Vec<_> = commands.iter().filter(|c| !matches!(decide("Bash(touch *)", c), RuleDecision::Deny(_))).collect();
    assert!(missed.is_empty(), "應命中：{missed:#?}");
    for command in commands {
        let ask = evaluate_rules(&rules(&["Bash"]), &rules(&["Bash(touch *)"]), &[], "Bash", Some(command));
        assert!(matches!(ask, RuleDecision::Ask(_)), "ask {command:?}");
    }
}

/// 沒有命中，但看不出內容：詢問，`-p` 拒絕。
fn all_unclear(commands: &[&str]) {
    let wrong: Vec<_> = commands.iter().map(|c| (c, decide("Bash(touch *)", c))).filter(|(_, d)| !matches!(d, RuleDecision::Ask(_))).collect();
    assert!(wrong.is_empty(), "應詢問：{wrong:#?}");
    // 沒有帶範圍的 deny、ask 時照常執行
    for command in commands {
        let free = evaluate_rules(&rules(&["Bash"]), &[], &rules(&["Edit(a)"]), "Bash", Some(command));
        assert!(matches!(free, RuleDecision::Allow(_)), "{command:?}");
    }
}

fn none_denied(commands: &[&str]) {
    let wrong: Vec<_> = commands.iter().map(|c| (c, decide("Bash(touch *)", c))).filter(|(_, d)| !matches!(d, RuleDecision::Allow(_))).collect();
    assert!(wrong.is_empty(), "不應命中：{wrong:#?}");
}

/// AC-153-20。
#[test]
fn commands_inside_shells_eval_and_find() {
    all_denied(&[
        "bash -c 'touch pwn'", "sh -c \"true; touch pwn\"", "timeout 5 bash -lc 'touch pwn'", "eval 'touch pwn'", "find . -name f.txt -exec touch pwn ';'",
        "zsh -c 'touch pwn'", "dash -c 'touch pwn'", "ksh -c 'touch pwn'", "/bin/sh -ec 'touch pwn'", "bash -o pipefail -c 'touch pwn'", "sudo -n sh -c 'touch pwn'",
        "find . -execdir touch pwn \\;", "find . -ok touch pwn \\;", "find . -okdir touch {} \\;", "find . -exec touch {} +", "find . -exec true \\; -exec touch pwn \\;",
        "find . -exec sh -c 'touch \"$1\"' _ {} \\;", "find . -exec env touch pwn \\;", "echo a | xargs sh -c 'touch pwn'", "eval touch pwn", "eval -- touch pwn",
        "sh -c \"sh -c 'touch pwn'\"", "eval 'eval \"touch pwn\"'", "true && (bash -c 'touch pwn')", "echo $(sh -c 'touch pwn')", "bash -c 'if true; then touch pwn; fi'",
        "command eval 'touch pwn'", "bash -c $'touch pwn'", "bash -c 'touch pwn' _ $X", "sh -c '\"$@\"' _ touch pwn", "sh -c '$0 pwn' touch", "sh -c '$1 pwn' _ touch",
        "sh -c 'touch pwn", "x=1 sh -c 'touch pwn'", "env -S 'sh -c \"touch pwn\"'",
        "trap 'touch pwn' EXIT", "trap -- 'touch pwn' EXIT", "bash <<< 'touch pwn'", "bash <<< touch", "sh -s <<< 'touch pwn'", "bash /dev/stdin <<< 'touch pwn'",
        "echo ${ touch pwn; }", "echo ${| touch pwn; }", "echo \"${ touch pwn; }\"", "bash -c 'echo ${ touch pwn; }'",
    ]);
    none_denied(&[
        "bash -c 'echo touch pwn'", "eval 'echo touch pwn'", "find . -name touch", "find . -exec echo touch \\;", "bash touch.sh", "bash -c 'echo \"$1\"' _ touch",
        "trap - EXIT", "trap -p", "trap '' INT", "bash --version", "sh x.sh 'touch pwn'", "bash", "bash -s", "echo eval 'touch pwn'", "python3 -c 'touch pwn'",
        "bash -c 'x=1; echo \"$x\"'", "find . -name '*.rs' -exec grep -n touch {} +", "echo <<< 'touch pwn'", "echo ${x:-touch pwn}",
    ]);
}

#[test]
fn unknown_contents_ask() {
    all_unclear(&[
        "bash -c \"$CMD\"", "sh -c \"echo $X\"", "eval \"$CMD\"", "eval $(cat f)", "trap \"$x\" EXIT", "bash <<< \"$x\"", "bash <<< $(cat f)", "bash -c \"$(cat f)\"",
        "bash <(echo a)", "bash < <(echo a)", "source <(echo a)", ". <(echo a)", "source /dev/stdin <<< 'echo a'", "bash -c 'echo `a",
        "bash -c 'eval \"$1\"' _ x",
    ]);
}

/// AC-153-25。
#[test]
fn sourced_output_and_renamed_commands() {
    all_unclear(&["source <(cat f)", ". <(cat f)"]);
    all_denied(&[
        "source <(echo 'touch pwn')", ". <(printf 'touch pwn')", "source <(touch pwn)", "source <<< 'touch pwn'", ". /dev/stdin <<< 'touch pwn'", "hash -p /bin/echo touch; touch pwn", "hash -p /usr/bin/touch foo; foo pwn",
        "hash -p/usr/bin/touch foo", "hash -rp /usr/bin/touch foo && foo pwn", "command hash -p /usr/bin/touch foo",
    ]);
    // 只有改名前的路徑是命令本身；改名後的呼叫也以路徑比對
    assert!(matches!(decide("Bash(touch pwn)", "hash -p /usr/bin/touch foo; foo pwn"), RuleDecision::Deny(_)));
    none_denied(&["source ./ok.sh", ". ./ok.sh", "source ./touch", "hash -r", "hash touch", "hash -p /bin/echo foo; foo touch"]);
}

/// AC-153-26。
#[test]
fn leading_words_that_may_be_empty() {
    all_denied(&[
        "$x touch f", "${x} touch f", "$x $y touch f", "$x$y touch f", "x=; $x touch f", "$(true) touch f", "`true` touch f", "${ :; } touch f", "${| :; } touch f",
        "{,} touch f", "t{ouc,}h f", "touc{h,} f", "timeout 5 t{ouc,}h f", "\"$@\" touch f", "\"${a[@]}\" touch f", "\"$@$x\" touch f", "A=1 $x touch f", "$x >o touch f", "! $x touch f", "true && $x touch f",
        "($x touch f)", "timeout 5 $x touch f", "env $x touch f", "$x env touch f", "bash -c '$x touch f'",
        "$* touch f", "${x:+a} touch f", "\"${@:1}\" touch f", "\"${!p@}\" touch f", "{,,} touch f", "{,}$x touch f", "{$x,} touch f", "timeout $x 5 touch f",
        "timeout -k $x 1 5 touch f", "timeout $x $y 5 $z touch f", "env $x -i touch f", "$x timeout 5 $y env $z touch f", "bash $x -c 'touch f'", "bash -c $x 'touch f'",
        "bash $x $y -c 'touch f'", "find . -exec $x touch f \\;", "xargs $x touch", "$x bash -c '$y touch f'", "eval $x touch f", "$x eval 'touch f'", "echo $($x touch f)",
        "sudo $x -n $y touch f", "$x\\\n touch f", "if $x touch f; then :; fi", "f() { $x touch f; }; f", "trap '$x touch f' EXIT", "$! touch f",
    ]);
    none_denied(&[
        "$x echo ok", "\"$x\" touch f", "\"$*\" touch f", "$x\"\" touch f", "$x'' touch f", "\"${a[*]}\" touch f", "\"$(true)\" touch f", "\"`true`\" touch f", "$'' touch f",
        "a$x touch f", "${x}/bin touch f", "\"$x\"$y touch f", "\"$@\"\"\" touch f", "{} touch f", "{a,} touch f", "{,a} touch f", "$? touch f", "$# touch f", "$((1)) touch f",
        "echo $x touch f", "timeout 5 echo $x touch f", "find . $x touch f", "\\$x touch f", "'$x' touch f",
    ]);
    // 原文仍照樣比對；規則指名變數也有效
    assert!(matches!(decide("Bash($x *)", "true; $x touch f"), RuleDecision::Deny(_)));
}

/// AC-153-27。
#[test]
fn names_assigned_in_the_same_command() {
    all_denied(&[
        "x=touch; $x f", "x=touch && \"$x\" f", "x=touch; ${x} f", "x=tou; y=ch; $x$y f", "x='env touch'; $x f", "export x=env; $x touch f", "x=\"env\"; $x touch f",
        "x=/usr/bin/touch; $x f", "y=touch; x=$y; $x f", "x=touch; g(){ $x f; }; g", "x=echo; if true; then x=touch; fi; $x f",
        "x=tou; ${x}ch f", "x=env; $x touch f", "$x f; x=touch", "(x=touch); $x f", "declare x=touch; $x f", "typeset -g x=touch; $x f", "readonly x=touch; $x f",
        "g(){ local x=touch; $x f; }; g", "export 'x=touch'; $x f", "x='tou'\"ch\"; $x f", "x=to\\uch; $x f", "x=$'touch'; $x f", "x=touch; timeout 5 $x f", "x=5; timeout $x touch f",
        "x='-k 1 5'; timeout $x touch f", "x=touch; bash -c \"$x f\"", "export x=touch; bash -c '$x f'", "x=touch bash -c '$x f'", "env x=touch sh -c '$x f'",
        "x=touch; eval '$x f'", "x=touch; find . -exec $x f \\;", "x=touch; echo $($x f)", "x='bash -c'; $x 'touch f'", "x=-c; bash $x 'touch f'", "x=sh; $x -c 'touch f'",
        "z=touch; y=$z; x=$y; $x f", "x='touch f'; $x", "x=' touch '; $x f", "x=\"$y\"; y=touch; $x f", "x=touch; $z $x f", "x=; $x touch f",
        "x=touch; {,}$x f", "x=touch; \"$@\"$x f", "x=touch; $x\"$@\" f", "x=touch; $x$y f", "touch$y f", "x=touch; $x$y f; y=a", "to${y}uch f", "\"touch$y\" f", "{touch,f}", "{,}{touch,f}",
        "timeout {5,touch} f", "x=touch; {$x,f}",
        // 代價（FR-153-37）：變數有值時也擋
        "x=echo; $x touch f",
    ]);
    none_denied(&[
        "x=env; $x echo ok", "x=env; echo touch f", "x=echo; $x hi", "x='env touch'; \"$x\" f", "x=touch; echo $x f", "x=touch", "x=touch; '$x' f",
        "x=$x; $x f", "x=$y; y=$x; $x f", "x=tou; $x f",
    ]);
}

#[test]
fn too_many_combinations_ask() {
    let two_each: String = (0..40).map(|i| format!("a{i}=t; a{i}=o; ")).collect();
    let name: String = (0..40).map(|i| format!("${{a{i}}}")).collect();
    let doubling: String = (1..60).map(|i| format!("x{i}=$x{}$x{}; ", i - 1, i - 1)).collect();
    let chain: String = (1..100_000).map(|i| format!("x{i}=$x{}; ", i - 1)).collect();
    all_unclear(&[
        &format!("{two_each}{name} f"),
        &format!("x0=ab; {doubling}$x59 f"),
        &format!("x0=ab; {chain}$x99999 f"),
        &format!("{}touch f", "timeout $a ".repeat(40)),
    ]);
    // 32 種以內仍逐一比對
    let five: String = (0..5).map(|i| format!("b{i}=t; b{i}=; ")).collect();
    all_denied(&[&format!("{five}$b0$b1$b2$b3${{b4}}ouch f")]);
}

/// 很長或很深的輸入在合理時間內結束，而且不會用完堆疊。
#[test]
fn large_inputs_finish() {
    let started = std::time::Instant::now();
    let long = "a ".repeat(200_000);
    let nested = (0..30).fold("touch f".to_string(), |inner, _| format!("eval {inner}"));
    let quoted = (0..12).fold("touch f".to_string(), |inner, _| format!("sh -c '{}'", inner.replace('\'', "'\\''")));
    for command in [
        format!("$x {long}"),
        format!("{} touch f", "$x ".repeat(100_000)),
        format!("{}touch f", "find . -exec ".repeat(20_000)),
        format!("{}touch f", "env $x ".repeat(20_000)),
        format!("bash -c '{long}'"),
        format!("x=touch; {}", "$x f; ".repeat(20_000)),
        format!("x='{}'; $x", "touch ".repeat(20_000)),
        nested,
        quoted[..quoted.len().min(200_000)].to_string(),
    ] {
        assert!(!matches!(decide("Bash(touch *)", &command), RuleDecision::Unmatched), "{}", &command[..60]);
    }
    assert!(started.elapsed().as_secs() < 120, "{:?}", started.elapsed());
}

/// FR-153-34：帶 `*` 的規則不放行；完全相同的規則仍放行。
#[test]
fn programs_that_run_other_commands_need_an_exact_rule() {
    let allowed = |rule: &str, command: &str| matches!(evaluate_rules(&rules(&[rule]), &[], &[], "Bash", Some(command)), RuleDecision::Allow(_));
    for (rule, command) in [
        ("Bash(flock *)", "flock l touch pwn"),
        ("Bash(setsid *)", "setsid touch pwn"),
        ("Bash(watch *)", "watch touch pwn"),
        ("Bash(ionice *)", "ionice -c2 touch pwn"),
        ("Bash(trap *)", "trap 'touch pwn' EXIT"),
        ("Bash(xargs *)", "xargs flock l touch"),
        ("Bash(find *)", "find . -name zz -delete"),
        ("Bash(find *)", "find . -exec touch pwn \\;"),
        ("Bash(find *)", "find . -execdir touch pwn \\;"),
        ("Bash(find *)", "find . -ok touch pwn \\;"),
        ("Bash(find *)", "find . -okdir touch pwn \\;"),
        ("Bash(find *)", "find . -fprint pwn"),
        ("Bash(find *)", "find . -fprintf pwn x"),
        ("Bash(find *)", "find . -fprint0 pwn"),
        ("Bash(find *)", "find . -fls pwn"),
        ("Bash(find *)", "find -files0-from f"),
        ("Bash(find . *)", "timeout 5 find . '-delete'"),
        ("Bash(hash *)", "hash -p /bin/touch x"),
        ("Bash(source *)", "source /dev/stdin <<< 'touch pwn'"),
        ("Bash(. *)", ". /dev/stdin <<'E'\ntouch pwn\nE"),
    ] {
        assert!(!allowed(rule, command), "{rule} {command:?}");
        assert!(command.contains('\n') || allowed(&format!("Bash({command})"), command), "完全相同：{command:?}");
    }
    let find_free = ["find . -name zz", "find . -type f", "find . -print"];
    find_free.iter().for_each(|c| assert!(allowed("Bash(find *)", c), "{c}"));
    // `hash -p` 之後的名稱不可信
    let both = rules(&["Bash(hash *)", "Bash(x *)"]);
    assert_eq!(evaluate_rules(&both, &[], &[], "Bash", Some("hash -p /bin/touch x; x pwn")), RuleDecision::Unmatched);
    // allow 不因略過或代換而放行
    for command in ["$x echo ok", "x=echo; $x ok", "{,} echo ok", "bash -c 'echo ok'", "eval 'echo ok'"] {
        assert!(!allowed("Bash(echo *)", command), "{command:?}");
        assert!(allowed(&format!("Bash({command})"), command), "{command:?}");
    }
}

/// 印出判定時間；上限取寬，實際數值以 `cargo test --release` 量測。
#[test]
fn judging_time() {
    let sixteen: String = (0..4).map(|i| format!("a{i}=x; a{i}=y; ")).collect();
    let cases = [
        ("一般", "cargo test --workspace".to_string()),
        ("變數指定", "x=env; $x cargo test".to_string()),
        ("16 種組合", format!("{sixteen}$a0$a1$a2$a3 f")),
        ("巢狀", "bash -c 'eval \"find . -exec sh -c true \\;\"'".to_string()),
    ];
    for (name, command) in cases {
        let start = std::time::Instant::now();
        (0..20).for_each(|_| drop(decide("Bash(touch *)", &command)));
        let each = start.elapsed() / 20;
        println!("{name}：{each:?}");
        assert!(each < std::time::Duration::from_secs(1), "{name}：{each:?}");
    }
}
