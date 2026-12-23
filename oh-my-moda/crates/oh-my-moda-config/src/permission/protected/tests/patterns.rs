//! D-193：萬用字元與變數寫法的刪除目標（REQ-289 FR-289-05 f-1、f-2，AC-289-09）。
//!
//! 只驗證判定結果，不執行任何命令。

use std::time::{Duration, Instant};

use super::Fx;
use crate::permission::protected::Hit;

fn fixture() -> Fx {
    let fx = Fx::new();
    std::fs::create_dir_all(fx.at("home/proj/logs/a/b")).unwrap();
    std::fs::write(fx.at("home/proj/logs/a/b/f"), "").unwrap();
    std::fs::write(fx.at("home/proj/sub/f"), "").unwrap();
    fx
}

fn unknown(fx: &Fx, commands: &[&str]) {
    for c in commands {
        assert!(matches!(fx.bash(c), Some(Hit::UnknownRemoval(_))), "應為無法判斷：{c} → {:?}", fx.bash(c));
    }
}

/// 不看目前展開的結果，也不論是否遞迴。
#[test]
fn wildcards_below_other_wildcards() {
    let fx = fixture();
    fx.critical(&[
        "rm -rf logs/*/*", "rm -rf logs/*/", "rm -rf logs/*/*/*", "rm -rf logs/a*/*", "rm -rf logs/?/*", "rm -rf logs/[ab]/*",
        "rm -rf /tmp/x/*/*", "rm -rf */*", "rm -rf */", "rm logs/*/*", "rmdir logs/*/", "rm -rf logs/a*/", "rm -rf logs/*/*/",
        "rm -rf logs/*//*", "rm -rf logs/*/**", "rm -rf missing/*/*", "rm -rf ~/other/*/*", "rm -rf logs/{*,b}/*", "rm -rf logs/{*/,b}",
        "rm -rf x logs/*/*", "(rm -rf logs/*/*)", "rm -rf logs/*/x/*", "rm -rf $D*/", "rm -rf \"${D:?}\"/*/*",
    ]);
    fx.ordinary(&[
        "rm -rf logs/*", "rm -rf logs/a/*", "rm -rf logs/a*", "rm -rf logs/**", "rm -rf logs/*/x", "rm -rf logs/*/*.log", "rm -rf logs/*/.*",
        "rm -rf logs/{a,b}/*", "ls logs/*/*",
    ]);
}

/// f-2 不分有無引號或跳脫；其他判定仍把引號內的 `*` 當一般字元。
#[test]
fn quoted_wildcards_count_too() {
    let fx = fixture();
    fx.critical(&[
        "rm -rf \"logs/*/*\"", "rm -rf 'logs/*/*'", "rm -rf \"logs/*/\"", "rm -rf 'logs/a*/*'", "rm -rf \"logs/?/*\"", "rm -rf 'logs/[ab]/*'",
        "rm -rf logs/'*'/*", "rm -rf \"logs/*\"/*", "rm -rf logs/\\*/", "rm -rf logs/\\*/\\*", "rm \"logs/*/*\"", "rmdir 'logs/*/'",
        "cd logs && rm -rf '*'", "cd logs && rm -rf \"a/*\"", "(cd logs && rm -rf \"./*\")", "rm -rf \"$DIR/*/\"", "rm -rf \"$DIR/*/*\"",
    ]);
    fx.ordinary(&[
        "rm -rf \"logs/*\"", "rm -rf 'logs/a/*'", "rm -rf 'logs/a*'", "rm -rf \"logs/*/x\"", "rm -rf 'logs/*/*.log'", "rm -rf \"logs/**\"", "rm -rf '*'",
        "rm -rf \"./*\"", "rm -rf 'logs/{a,b}/*'", "cd logs && rm -rf 'a/*.log'", "cd logs && rm -rf \"a\"", "cd logs && rm -rf '/srv/a/b/*'",
    ]);
    unknown(&fx, &["rm -rf \"$DIR/*\"", "rm -rf \"$DIR/*.log\""]);
}

#[test]
fn everything_after_a_directory_change() {
    let fx = fixture();
    fx.critical(&[
        "cd logs && rm -rf a/*", "cd logs; rm -rf a/*", "(cd logs && rm -rf *)", "cd logs && rm -rf ./a/*", "cd logs && rm -rf b/*/*",
        "pushd logs && rm -rf a/*", "cd logs && rm *", "cd logs && rm -rf ./*", "cd logs\nrm -rf *", "cd logs && (rm -rf a/*)",
        "cd logs && echo \"$(rm -rf a/*)\"", "command cd logs && rm -rf a/*", "cd logs && ls && rm -rf {a,b}/*", "cd logs && rm -rf \"${D:?}\"/*",
        "cd logs && rm -rf **",
    ]);
    fx.ordinary(&[
        "cd logs && rm -rf a", "cd logs && rm -rf a/b", "cd logs && rm -rf a/*.log", "cd logs && rm -rf a*",
        "(cd logs); rm -rf logs/a/*", "rm -rf logs/a/*; cd logs", "cd logs && rm -rf /srv/a/b/*", "cd logs && rm -rf ~/other/*",
    ]);
}

#[test]
fn only_backslashes() {
    let fx = fixture();
    fx.critical(&["rm -rf \"\\\\\"", "rm '\\'", "rm -rf \\\\", "rmdir '\\\\'", "rm -rf a '\\'"]);
    fx.ordinary(&["rm -rf '\\x'", "rm -rf 'a\\'"]);
}

/// D-135 沒有涵蓋的變數寫法。
#[test]
fn variables_followed_by_patterns_or_variables() {
    let fx = fixture();
    fx.critical(&[
        "rm -rf \"$DIR\"/*.log", "rm -f $DIR/*.log", "rm -rf \"$DIR\"/*/", "rmdir \"$DIR\"/*/", "rm -rf \"$DIR\"/{a,b}", "rm -rf $DIR/{a,b}.txt",
        "rm -rf \"$A/$B\"", "rmdir $A/$B", "rm -rf \"$A/$B/$C\"", "rm -rf \"${A:?}/$B\"", "rm -rf $1/*.log", "rm -rf \"$A/$B/\"",
        "HOME=/x; rm -rf $HOME/*.log",
    ]);
    unknown(&fx, &[
        "rm -rf \"${DIR:?}\"/*.log", "rm -rf \"${A:?}/${B:?}\"", "rm -rf \"${DIR:?}\"/{a,b}", "rm -rf \"$DIR\"", "rm -rf \"$DIR\"/x", "rm -rf $DIR/x*",
        "rm -rf \"$DIR\"/x/*.log", "rm -rf \"$DIR\"/*/x", "rm -rf \"$DIR/{a,b}\"", "rm -rf \"$DIR/*.log\"", "rm -rf \"$DIR\"/{a}", "rm -rf \"$DIR\"/x/{a,b}",
        "rm -rf \"$A$B\"", "rm -rf \"$A/x/$B\"", "rm -rf sub/$D", "rm -rf sub/$A/$B", "rm -rf /srv/a/$D", "rm -rf \"$HOME/$D\"", "set -- a; rm -rf $1/*.log",
    ]);
    fx.ordinary(&["rm -rf \"$HOME\"/other/*.log", "rm -rf \"$PWD\"/{a,b}"]);
}

#[test]
fn variables_holding_the_current_directory() {
    let fx = fixture();
    fx.critical(&[
        "D=$PWD; rm -rf \"$D\"", "D=\"$PWD\" && rm -rf \"${D:?}\"", "D=${PWD}; rm -r $D", "export D=$PWD; rm -rf $D", "D=$PWD; rmdir $D",
        "D=$PWD; rm -rf \"${D:?}\"/*", "D=$PWD/; rm -rf $D", "a && D=$PWD; rm -rf $D",
    ]);
    unknown(&fx, &[
        "D=$PWD; rm -rf \"$D/sub\"", "D=$(pwd); rm -rf \"$D/sub\"", "D=$PWD/sub; rm -rf \"$D\"", "D=$PWD; D=x; rm -rf $D", "PWD=/x; D=$PWD; rm -rf $D",
        "D=$OLDPWD; rm -rf $D",
    ]);
}

/// 同一個命令內確定設為固定文字的變數不會是空的，以實際內容判定。
#[test]
fn variables_with_a_known_value() {
    let fx = fixture();
    unknown(&fx, &[
        "D=sub; rm -rf \"$D\"/*", "D='sub' && rm -rf $D/*", "export D=sub; rm -rf ${D}/*", "D=sub; mkdir -p $D; rm -rf $D/*.log", "D=/srv/a/b; rm -rf $D/*",
        "D=sub; rm -rf \"$D\"/{a,b}", "D=sub; rm -rf \"$D/$E\"", "D=sub; rm -rf $D",
    ]);
    fx.critical(&[
        "D=/; rm -rf $D/*", "D=.; rm -rf \"$D\"/*", "D=..; rm -rf $D", "D=~; rm -rf $D/*", "D=; rm -rf $D/*", "D=''; rm -rf $D/*", "D=sub; D=; rm -rf $D/*",
        "D=sub; unset D; rm -rf $D/*", "D=sub; read D; rm -rf $D/*", "D=sub; command read D; rm -rf $D/*", "D=sub; eval D=; rm -rf $D/*",
        "D=sub; . ./env; rm -rf $D/*", "D=sub; a && D=; rm -rf $D/*", "a && D=sub; rm -rf $D/*", "D=sub; for D in ''; do rm -rf $D/*; done",
        "D=sub; for D in ''; do a; done; rm -rf $D/*", "D=sub; f() { rm -rf $D/*; }; D=; f", "D=sub rm -rf $D/*", "(D=sub); rm -rf $D/*",
        "D=sub; rm -rf $E/*", "D=sub; rm -rf $D/*/", "D=a; cd logs; rm -rf $D/*", "D=/usr; rm -rf \"${D:?}\"", "D=sub; IFS=u; rm -rf $D/*",
        "D='a /'; rm -rf $D/*", "D=sub; declare -n R=D; R=; rm -rf $D/*", "D=sub; $X D; rm -rf $D/*", "D=sub; D+=$X; rm -rf ${D%x}/*",
        "D=sub; printf -v D ''; rm -rf $D/*", "D=sub; D[0]=; rm -rf $D/*",
    ]);
    fx.protected(&["D=.git; rm -rf $D"]);
}

/// 連續切換到不存在的目錄時，可能的目錄不得成倍增加；超過上限就從嚴。
#[test]
fn many_missing_directories_are_judged_quickly() {
    let fx = fixture();
    let cds = |n: usize| (0..n).map(|i| format!("cd missing{i}; ")).collect::<String>();
    fx.ordinary(&[&format!("{}rm -rf x", cds(3))]);
    for script in [format!("{}rm -rf x", cds(30)), format!("{}rm -rf \"$PWD/x\"", cds(30)), format!("{}cd -; rm -rf x", cds(30)), format!("if a; then {}fi; rm -rf x", cds(30))] {
        let start = Instant::now();
        assert!(matches!(fx.bash(&script), Some(Hit::CriticalRemoval(_))), "{script}");
        assert!(start.elapsed() < Duration::from_secs(1), "{:?} {script}", start.elapsed());
    }
}
