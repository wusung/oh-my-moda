//! 清單中取值的選項與真正的程式核對：程式若不取值，後面的路徑會被當成檔案讀取，判定卻沒有檢查它。
//!
//! 以不存在的路徑執行，看程式有沒有回報找不到這個檔案。只在 Linux 執行：macOS 的程式選項不同。

use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::{Command, Stdio};

mod ps;

use super::super::commands::{Args, COMMANDS};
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

#[test]
fn options_with_values_take_the_next_word() {
    let _alone = crate::permission::protected::tests::alone();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a"), "1\n").unwrap();
    let (mut checked, mut skipped, mut wrong) = (0, Vec::new(), Vec::new());
    for row in COMMANDS {
        let (spec, pattern) = match &row.args {
            Args::Files(spec) => (spec, &[][..]),
            // 以 `-e` 指定樣式時它會變成檔案，所以用存在的檔名
            Args::Search(spec) => (spec, &["a"][..]),
            Args::Free | Args::Own(_) => continue,
        };
        let short = spec.values.chars().map(|c| format!("-{c}"));
        let options: Vec<String> = short.chain(spec.long_values.iter().map(|name| format!("--{name}"))).collect();
        if options.is_empty() {
            continue;
        }
        // `cut` 沒有指定欄位時，不開檔就結束
        let required = if row.name == "cut" { &["-f1"][..] } else { &[] };
        // 對照組：這個方法看得出程式開啟了檔案
        match opens_missing(dir.path(), row.name, &[required, pattern, &[MISSING, "a"]].concat()) {
            None => {
                skipped.push(row.name);
                continue;
            }
            Some(seen) => assert!(seen, "{}：看不出是否開啟檔案", row.name),
        }
        for option in &options {
            let alone = [&[option.as_str(), MISSING][..], pattern, &["a"]].concat();
            let with_required = [required, &alone[..]].concat();
            for args in [alone, with_required] {
                if opens_missing(dir.path(), row.name, &args) == Some(true) {
                    wrong.push(format!("{} {}", row.name, args.join(" ")));
                }
            }
            checked += 1;
        }
    }
    for option in FIND_VALUES {
        match opens_missing(dir.path(), "find", &[".", "-maxdepth", "0", option, MISSING]) {
            None => skipped.push("find"),
            Some(true) => wrong.push(format!("find . {option}")),
            Some(false) => checked += 1,
        }
    }
    match opens_missing(dir.path(), "date", &["-d", MISSING]) {
        None => skipped.push("date"),
        Some(true) => wrong.push("date -d".to_string()),
        Some(false) => checked += 1,
    }
    skipped.dedup();
    // 直接寫 stderr：`eprintln!` 會被測試框架攔下
    let _ = writeln!(std::io::stderr(), "取值選項：已核對 {checked} 個；沒有安裝而略過：{skipped:?}");
    assert!(wrong.is_empty(), "取值選項的值被當成檔案開啟：{wrong:#?}");
    assert!(checked > 0, "沒有核對任何選項");
}
