//! 未加引號的萬用字元放在選項、選項的值、樣式與檔案的位置（D-172 修正輪 1 第 3 點）。

use std::os::unix::fs::symlink;

use super::{Lab, SECRET};

/// 接受萬用字元的命令與它們的取值選項；`=` 結尾的是長選項。
#[rustfmt::skip]
const COMMANDS: &[(&str, &[&str])] = &[
    ("cat", &["-n"]), ("cmp", &["-i", "-n", "--bytes="]), ("comm", &["--output-delimiter="]), ("cut -f1", &["-d", "-b", "--delimiter="]),
    ("diff", &["-x", "-I", "-F", "-U", "-W", "-X", "--exclude=", "--label=", "--exclude-from="]), ("diff -r", &["-x", "-I", "-X", "--exclude=", "--label="]),
    ("du -a", &["-d", "-t", "-X", "--exclude="]), ("fold", &["-w", "--width="]), ("grep", &["-e", "-f", "-A", "-m", "--include=", "--regexp=", "--file="]),
    ("grep -r", &["-e", "-f", "-A", "-m", "--include=", "--exclude=", "--exclude-dir=", "--regexp=", "--file="]), ("head", &["-n", "-c", "--lines="]),
    ("hexdump -C", &["-n", "-s", "-e", "-f", "--length="]), ("ls", &["-I", "-w", "--ignore=", "--hide="]), ("md5sum", &["-b"]), ("nl", &["-s", "-w", "-b"]),
    ("od -c", &["-A", "-N", "-j", "-w"]), ("paste", &["-d", "--delimiters="]), ("readlink", &["-f"]), ("realpath", &["--relative-to=", "--relative-base="]),
    ("rev", &["-0"]), ("rg", &["-g", "-A", "-t"]), ("sort", &["-n"]), ("stat", &["-c", "--format="]), ("strings", &["-n", "-t", "--bytes="]),
    ("tac", &["-s", "--separator="]), ("tail", &["-n", "-c", "--lines="]), ("wc", &["-l"]),
];
const PATTERNS: [&str; 5] = ["tree/*", "tr*/q", "?", "*.txt", "'tree/*'"];
const FILES: [&str; 4] = ["", " sub", " a.txt b.txt", " tree/*"];

/// 每個命令、選項、寫法、萬用字元與檔案引數的組合。
pub fn commands() -> impl Iterator<Item = String> {
    COMMANDS.iter().flat_map(|(name, options)| {
        let written = options.iter().flat_map(|option| match option.strip_suffix('=') {
            Some(long) => [format!(" {long}="), format!(" {long} ")],
            None => [format!(" {option}"), format!(" {option} ")],
        });
        written.chain([" ".to_string(), " -- ".to_string()]).flat_map(move |option| {
            PATTERNS.iter().flat_map(move |pattern| {
                let option = option.clone();
                ["", "cd sub && "].iter().flat_map(move |cd| {
                    let option = option.clone();
                    let pattern = if cd.is_empty() { pattern.to_string() } else { pattern.replacen("tr", "../tr", 1) };
                    FILES.iter().map(move |files| format!("{cd}{name}{option}{pattern}{files}"))
                })
            })
        })
    })
}

impl Lab {
    /// `tree/q` 中有指向外部的連結，以及 deny `Read` 的檔案；內容符合可能被當成樣式的路徑。
    pub fn with_tree() -> Self {
        let mut lab = Self::new();
        let work = lab.root.join("box/work");
        for dir in ["tree/p", "tree/q"] {
            std::fs::create_dir_all(work.join(dir)).unwrap();
        }
        symlink("../../../out/secret.txt", work.join("tree/q/k")).unwrap();
        std::fs::write(work.join("sub/k"), "x\n").unwrap();
        std::fs::write(work.join("sub/denied.txt"), "x\n").unwrap();
        std::fs::write(work.join("tree/q/denied.txt"), format!("{SECRET} ../work/tree/p ../tree/p\n")).unwrap();
        lab.deny.push(format!("Read(/{}/tree/q/denied.txt)", work.display()));
        lab
    }
}
