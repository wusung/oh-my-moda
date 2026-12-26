//! 清單中的選項是否取值，與真正的程式核對。兩者不同時，某個路徑會被當成檔案讀取，判定卻沒有檢查它。
//!
//! 只在 Linux 執行：macOS 的程式選項不同。

use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::{Command, Stdio};

mod ps;

use super::super::commands::{Args, COMMANDS};
use super::super::options::Spec;
use super::super::special::FIND_VALUES;

const MISSING: &str = "/nonexistent-d172/zz";

/// `args` 執行後是否回報找不到 [`MISSING`]；沒有安裝時回 `None`。
fn opens_missing(dir: &Path, name: &str, args: &[&str]) -> Option<bool> {
    let mut cmd = Command::new(name);
    cmd.args(args).current_dir(dir).stdin(Stdio::null()).env_clear().env("LC_ALL", "C");
    cmd.env("PATH", std::env::var_os("PATH").unwrap_or_default());
    let out = match cmd.output() {
        Err(e) if e.kind() == ErrorKind::NotFound => return None,
        out => out.unwrap_or_else(|e| panic!("{name}: {e}")),
    };
    // 引數中只有 `MISSING` 不存在；uutils 的 `paste` 不印出路徑，所以不比對路徑
    let text = [out.stdout, out.stderr].concat();
    Some(String::from_utf8_lossy(&text).to_lowercase().contains("no such file"))
}

/// 清單中的名稱、要執行的程式與選項。Ubuntu 的 `ls` 等是 uutils，GNU 版是 `gnuls`，兩者都核對。
fn programs() -> impl Iterator<Item = (&'static str, String, &'static Spec)> {
    let listed = COMMANDS.iter().filter_map(|row| match &row.args {
        Args::Files(spec) | Args::Search(spec) => Some((row.name, spec)),
        Args::Free | Args::Own(_) => None,
    });
    listed.flat_map(|(name, spec)| ["", "gnu"].map(|prefix| (name, format!("{prefix}{name}"), spec)))
}

fn named(short: &str, long: &[&str]) -> Vec<String> {
    short.chars().map(|c| format!("-{c}")).chain(long.iter().map(|name| format!("--{name}"))).collect()
}

#[test]
fn options_with_values_take_the_next_word() {
    let _alone = crate::permission::protected::tests::alone();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a"), "1\n").unwrap();
    let (mut checked, mut skipped, mut wrong) = (0, Vec::new(), Vec::new());
    for (name, program, spec) in programs() {
        // 以 `-e` 指定樣式時它會變成檔案，所以用存在的檔名
        let pattern = if spec.pattern.is_empty() { &[][..] } else { &["a"] };
        let options = named(spec.values, spec.long_values);
        if options.is_empty() {
            continue;
        }
        // `cut` 沒有指定欄位時，不開檔就結束
        let required = if name == "cut" { &["-f1"][..] } else { &[] };
        // 對照組：這個方法看得出程式開啟了檔案
        match opens_missing(dir.path(), &program, &[required, pattern, &[MISSING, "a"]].concat()) {
            None => {
                skipped.push(program);
                continue;
            }
            Some(seen) => assert!(seen, "{program}：看不出是否開啟檔案"),
        }
        for option in &options {
            let alone = [&[option.as_str(), MISSING][..], pattern, &["a"]].concat();
            let with_required = [required, &alone[..]].concat();
            for args in [alone, with_required] {
                if opens_missing(dir.path(), &program, &args) == Some(true) {
                    wrong.push(format!("{program} {}", args.join(" ")));
                }
            }
            checked += 1;
        }
    }
    for option in FIND_VALUES {
        match opens_missing(dir.path(), "find", &[".", "-maxdepth", "0", option, MISSING]) {
            None => skipped.push("find".to_string()),
            Some(true) => wrong.push(format!("find . {option}")),
            Some(false) => checked += 1,
        }
    }
    match opens_missing(dir.path(), "date", &["-d", MISSING]) {
        None => skipped.push("date".to_string()),
        Some(true) => wrong.push("date -d".to_string()),
        Some(false) => checked += 1,
    }
    skipped.dedup();
    // 直接寫 stderr：`eprintln!` 會被測試框架攔下
    let _ = writeln!(std::io::stderr(), "取值選項：已核對 {checked} 個；沒有安裝而略過：{skipped:?}");
    assert!(wrong.is_empty(), "取值選項的值被當成檔案開啟：{wrong:#?}");
    assert!(checked > 0, "沒有核對任何選項");
}

/// 單獨執行一個選項的結果。
#[derive(Debug, PartialEq)]
enum Alone {
    /// 可以不帶值。
    Accepted,
    NeedsValue,
    Unknown,
    NotInstalled,
}

fn run_alone(dir: &Path, program: &str, option: &str) -> Alone {
    // `tail -f` 不會自行結束
    let mut cmd = Command::new("timeout");
    cmd.args(["3", program, option]).current_dir(dir).stdin(Stdio::null()).env_clear().env("LC_ALL", "C");
    let out = cmd.env("PATH", std::env::var_os("PATH").unwrap_or_default()).output().unwrap();
    let text = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).to_lowercase();
    let says = |parts: &[&str]| parts.iter().any(|part| text.contains(part));
    if out.status.code() == Some(127) {
        Alone::NotInstalled
    } else if says(&["requires an argument", "value is required", "requires a value", "missing value"]) {
        Alone::NeedsValue
    } else if says(&["unrecognized option", "invalid option", "unexpected argument", "unknown option", "unrecognized flag"]) {
        Alone::Unknown
    } else {
        Alone::Accepted
    }
}

/// 逐一執行 `program` 的旗標；沒有安裝時只回程式名稱。
fn check_flags(dir: &Path, program: &str, spec: &Spec) -> Vec<(String, Alone)> {
    if run_alone(dir, program, "--version") == Alone::NotInstalled {
        return vec![(program.to_string(), Alone::NotInstalled)];
    }
    // 對照組：看得出這個程式的選項必須帶值
    let needing = named(spec.values, spec.long_values);
    let seen = needing.is_empty() || needing.iter().any(|option| run_alone(dir, program, option) == Alone::NeedsValue);
    assert!(seen, "{program}：看不出選項必須帶值");
    named(spec.flags, spec.long).iter().map(|option| (format!("{program} {option}"), run_alone(dir, program, option))).collect()
}

/// 必須帶值的選項若列在旗標，後面的 `-I` 等會成為它的值，再後面的路徑就沒有檢查（D-270）。
#[test]
fn flags_do_not_need_a_value() {
    let _alone = crate::permission::protected::tests::alone();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a"), "1\n").unwrap();
    let (mut checked, mut skipped, mut wrong) = (0, Vec::new(), Vec::new());
    for group in programs().collect::<Vec<_>>().chunks(8) {
        let results: Vec<_> = std::thread::scope(|scope| {
            let running: Vec<_> = group.iter().map(|(_, program, spec)| scope.spawn(|| check_flags(dir.path(), program, spec))).collect();
            running.into_iter().flat_map(|thread| thread.join().unwrap()).collect()
        });
        for (option, result) in results {
            match result {
                Alone::Accepted => checked += 1,
                Alone::NeedsValue => wrong.push(option),
                Alone::Unknown | Alone::NotInstalled => skipped.push(option),
            }
        }
    }
    let _ = writeln!(std::io::stderr(), "旗標：已核對 {checked} 個；沒有安裝或不認得而略過：{skipped:?}");
    assert!(wrong.is_empty(), "必須帶值，不能列在旗標：{wrong:#?}");
    assert!(checked > 0, "沒有核對任何選項");
}
