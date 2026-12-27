//! D-194：內嵌腳本、相接的指令與群組任意巢狀時，判定都在 1 MB 的堆疊內完成。只判定，不執行任何命令。
//!
//! 堆疊溢位會中止整個行程，所以每一批案例都在子行程（重新執行本測試檔）中判定。
#![cfg(unix)]

use std::io::Write;
use std::path::Path;
use std::process::Command;

use oh_my_moda_config::permission::bash_files::files;
use oh_my_moda_config::permission::protected::{check, Hit, Session};

/// 判定執行緒的堆疊。worker 執行緒預設 2 MB；主執行緒 8 MB，判定之前已用掉一部分。
/// 最重的案例（[`scripts_down_to_deep_syntax_fit_the_stack`]）在 debug 版約用 450 KB。
const STACK: usize = 1 << 20;
const CASES: &str = "D194_CASES";
/// 案例檔中命令之間的分隔。
const END: char = '\x01';

/// 每行一個結果：`check` 是否為關鍵路徑。
fn judge(command: &str) -> bool {
    let (cwd, home) = (Path::new("/home/nobody-d194/proj"), Path::new("/home/nobody-d194"));
    files(oh_my_moda_config::bash_script::ShellKind::Sh, command, cwd, Some(home));
    let args = serde_json::json!({ "command": command });
    matches!(check("bash", &args, cwd, Some(home), &Session::default()), Some(Hit::CriticalRemoval(_)))
}

/// 由 [`run`] 在子行程執行；平常直接通過。
#[test]
fn child_judges_the_cases() {
    let Some(path) = std::env::var_os(CASES) else { return };
    let text = std::fs::read_to_string(path).unwrap();
    let work = move || {
        for (i, command) in text.split(END).enumerate() {
            eprintln!("begin {i}");
            eprintln!("result {i} {}", judge(command));
        }
    };
    std::thread::Builder::new().stack_size(STACK).spawn(work).unwrap().join().unwrap();
}

/// 在子行程判定全部命令，回傳各自是否為關鍵路徑。
fn run(commands: &[String]) -> Vec<bool> {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(commands.join(&END.to_string()).as_bytes()).unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap());
    child.args(["--exact", "d194_nesting_stack::child_judges_the_cases", "--nocapture"]).env(CASES, file.path());
    let out = child.output().unwrap();
    let log = String::from_utf8_lossy(&out.stderr);
    let results: Vec<bool> = log.lines().filter(|l| l.starts_with("result ")).map(|l| l.ends_with("true")).collect();
    if !out.status.success() || results.len() != commands.len() {
        let tail: Vec<_> = log.lines().rev().take(3).collect();
        panic!("判定第 {} 個命令時中止：{:?} {tail:?}\n{:.1500}", results.len(), out.status, commands[results.len().min(commands.len() - 1)]);
    }
    results
}

/// 全部列出，不在第一個失敗停止。
fn check_all(cases: &[(String, String)], critical: bool) {
    let failed: Vec<String> = cases
        .iter()
        .filter_map(|(name, command)| match std::panic::catch_unwind(|| run(std::slice::from_ref(command))) {
            Err(_) => Some(format!("{name}：中止")),
            Ok(got) => (got != [critical]).then(|| format!("{name}：關鍵路徑應為 {critical}")),
        })
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
}

fn nested(open: &str, times: usize, inner: &str, close: &str) -> String {
    format!("{}{inner}{}", open.repeat(times), close.repeat(times))
}

/// 每一層以同一份腳本再執行自己，引號不會變長，可以走到各種上限；`tail` 接在最內層的命令後面。
fn recursive(open: &str, times: usize, carriers: &str, tail: &str, close: &str) -> String {
    let script = nested(open, times, &format!("{carriers}sh -c \"$1\" _ \"$1\"{tail}"), close);
    let script = script.replace('\'', "'\\''");
    format!("sh -c '{script}' _ '{script}'")
}

/// （名稱, 群組開頭, 層數, 相接的指令, 群組結尾）：探測時溢位或接近上限的組合。
fn combinations() -> Vec<(&'static str, &'static str, usize, String, &'static str)> {
    vec![
        ("$( 40 + find -ok 40", "$(", 40, "find -ok ".repeat(40), ")"),
        ("$( 39 + find -ok 40", "$(", 39, "find -ok ".repeat(40), ")"),
        ("$( 39 + find -exec 39", "$(", 39, "find -exec ".repeat(39), ")"),
        ("$( 38 + find -exec 40", "$(", 38, "find -exec ".repeat(40), ")"),
        ("$( 20 + find -exec 40", "$(", 20, "find -exec ".repeat(40), ")"),
        ("$( 38 + find -exec 20", "$(", 38, "find -exec ".repeat(20), ")"),
        ("$( 38 + xargs 40", "$(", 38, "xargs ".repeat(40), ")"),
        ("$( 38 + env 40", "$(", 38, "env ".repeat(40), ")"),
        ("( 38 + find -exec 40", "(", 38, "find -exec ".repeat(40), ")"),
        ("( 38 + xargs 40", "(", 38, "xargs ".repeat(40), ")"),
        ("\"$( 38 + find -exec 30", "\"$(", 38, "find -exec ".repeat(30), ")\""),
        ("${ 38 + find -ok 40", "echo ${ ", 38, "find -ok ".repeat(40), "; }"),
        ("find -exec 40", "", 0, "find -exec ".repeat(40), ""),
        ("$( 38", "$(", 38, String::new(), ")"),
        ("腳本", "", 0, String::new(), ""),
        ("$( 1 + xargs 1", "$(", 1, "xargs ".into(), ")"),
        ("$( 5 + find -exec 5", "$(", 5, "find -exec ".repeat(5), ")"),
        ("$( 12 + xargs 12", "$(", 12, "xargs ".repeat(12), ")"),
    ]
}

#[test]
fn combined_nesting_fits_the_stack() {
    let cases: Vec<_> = combinations().into_iter().map(|(name, open, n, carriers, close)| (name.to_string(), recursive(open, n, &carriers, "", close))).collect();
    check_all(&cases, false);
}

/// 沒有走訪到的部分含刪除命令時從嚴。
#[test]
fn removals_below_the_limit_are_critical() {
    let mut cases: Vec<_> = combinations()
        .into_iter()
        .map(|(name, open, n, carriers, close)| (name.to_string(), recursive(open, n, &carriers, " 'rm -rf ~'", close)))
        .collect();
    // 刪除命令來自外層的引數，最內層只看得到 `$1`
    for (name, open, n, carriers, close) in combinations() {
        cases.push((format!("{name}，引數"), format!("set -- 'rm -rf ~'; {}", nested(open, n, &format!("{carriers}xargs xargs sh -c \"$1\""), close))));
    }
    // 太深而沒有走訪的 `${ …; }` 會改變目前的目錄與變數
    let shell = |inner: &str| format!("sh -c '{}'", inner.replace('\'', "'\\''"));
    let deep = |inner: &str| nested("(", 38, &shell(inner), ")");
    cases.push(("cd".into(), deep("cd sub; echo ${ echo ${ cd ..; }; }; rm -rf .")));
    cases.push(("HOME".into(), deep("echo ${ echo ${ HOME=/; }; }; rm -rf \"$HOME/usr\"")));
    cases.push(("變數".into(), deep("D=sub; echo ${ echo ${ D=; }; }; rm -rf \"$D\"/*")));
    check_all(&cases, true);
}

/// 只有解析會遞迴的寫法，以及解析後仍很深的寫法。
#[test]
fn deep_syntax_fits_the_stack() {
    let braces = |levels: usize, groups: usize| {
        nested(&format!("echo ${{ {}", "(".repeat(groups)), levels, "a", &format!("{}; }}", ")".repeat(groups)))
    };
    let cases = [
        ("$(", nested("$(", 39, "a", ")")),
        ("過深的 $(", nested("$(", 5_000, "a", ")")),
        ("(", nested("(", 39, "a", ")")),
        ("\"${x:-", nested("\"${x:-", 39, "a", "}\"")),
        ("\"${x:-$(", nested("\"${x:-$(", 19, "a", ")}\"")),
        ("$((", nested("$((", 19, "1", "))")),
        ("<(", nested("cat <(", 39, "a", ")")),
        ("here-doc", nested("cat <<E\n$(", 39, "a", ")\nE\n")),
        ("大括號", format!("rm -rf {}", nested("{a,", 5_000, "a", "}"))),
        ("case、if、{", nested("if a; then { case x in x) ", 1_000, "a", ";; esac; }; fi")),
        ("${ 與群組", braces(10, 30)),
        ("${ 與較多群組", braces(30, 30)),
        ("腳本內的 ${ 與群組", format!("bash -c '{}'", braces(30, 30))),
        ("${ 與更多群組", braces(38, 38)),
        ("${ 與 &>", nested("echo ${ ((((((((((", 30, "a &>f b", ")))))))))); }")),
    ];
    let commands: Vec<String> = cases.iter().map(|(_, command)| command.clone()).collect();
    let failed: Vec<_> = cases.iter().zip(&commands).filter(|(_, command)| std::panic::catch_unwind(|| run(std::slice::from_ref(command))).is_err()).map(|((name, _), _)| name).collect();
    assert!(failed.is_empty(), "{failed:?}");
}

/// 腳本一層接一層走到接近上限，最內層再解析一段很深的語法：每一層用的堆疊最多。
#[test]
fn scripts_down_to_deep_syntax_fit_the_stack() {
    let layer = "sh -c \"$1\" \"$@\"";
    let last = [
        nested("$(", 39, "a", ")"),
        nested("\"$(", 39, "a", ")\""),
        nested("\"${x:-$(", 19, "a", ")}\""),
        nested("echo ${ ((((((((((((((((((((((((((((((", 12, "a", ")))))))))))))))))))))))))))))); }"),
        nested("echo ${ ((((((((((", 10, "a &>f b", ")))))))))); }"),
    ];
    let commands: Vec<String> = [30, 36, 37, 38, 39, 45]
        .iter()
        .flat_map(|layers| last.iter().map(move |last| format!("sh -c '{layer}' _ {}'{last}'", format!("'{layer}' ").repeat(*layers))))
        .collect();
    run(&commands);
}

/// 固定種子的亂數；失敗時訊息中有命令可以重現。
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    /// 以隨機順序混合群組、相接的指令與腳本，最內層再執行 `$1`。
    fn script(&mut self) -> String {
        const LAYERS: [(&str, &str); 12] = [
            ("(", ")"), ("$(", ")"), ("\"$(", ")\""), ("echo ${ ", "; }"), ("a <(", ")"), ("`", "`"), ("xargs ", ""), ("find -exec ", ""),
            ("find . -execdir ", " \\;"), ("env sudo ", ""), ("env -C sub ", ""), ("setsid xargs env x=$1 ", ""),
        ];
        let (mut open, mut close) = (String::new(), String::new());
        let (mut backquoted, mut carrying) = (false, false);
        for _ in 0..self.below(8) {
            let (start, end) = LAYERS[self.below(LAYERS.len())];
            let carrier = start.ends_with(' ') && !start.starts_with("echo");
            // 反引號不能直接巢狀；相接的指令後面不能接 `(`
            if (start == "`" && backquoted) || (carrying && !carrier && start != "$(") {
                continue;
            }
            backquoted |= start == "`";
            carrying = carrier;
            let times = if start == "`" { 1 } else { [1, 2, 5, 12, 38][self.below(5)] };
            open += &start.repeat(times);
            close.insert_str(0, &end.repeat(times));
        }
        let shell = ["sh", "bash", "x=$1 sh", "sudo dash"][self.below(4)];
        let last = ["", "; rm -rf sub", "; cat $1", " \"$@\"", " &>f"][self.below(5)];
        format!("{open}{shell} -c \"$1\" _ \"$1\"{last}{close}")
    }
}

#[test]
fn random_nesting_fits_the_stack() {
    let mut random = Random(0x0D19_4D19_4D19_4D19);
    let command = |random: &mut Random| {
        let (first, second) = (random.script(), random.script());
        format!("sh -c '{first}' _ '{second}'; sh -c '{second}' _ '{second}'")
    };
    let commands: Vec<String> = (0..300).map(|_| command(&mut random)).collect();
    run(&commands);
}
