//! `sh`、`bash` 等 shell 的命令列：找出 `-c` 腳本在哪裡（D-194）。只解析選項，不決定如何判定。

/// shell 從哪裡取得命令；內容是引數的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invocation {
    /// `-c` 的腳本；後面的引數依序是 `$0`、`$1`…。
    Script(usize),
    /// 腳本檔。
    File(usize),
    Stdin,
    /// 只列印說明或版本。
    Nothing,
}

/// 能以 `-c` 執行腳本的 shell；`name` 是去掉目錄的名稱。`fish`、`python3` 等不算（REQ-289 G 段）。
pub fn is_shell(name: &str) -> bool {
    matches!(name, "bash" | "sh" | "zsh" | "dash" | "ksh")
}

/// 解析名為 `name` 的 shell 的引數。`-c` 之後仍可有其他選項；`-c` 優先於 `-s`。
pub fn invocation(name: &str, args: &[&str]) -> Invocation {
    let (mut at, mut inline, mut stdin) = (0, false, false);
    while let Some(option) = args.get(at).filter(|a| a.starts_with(['-', '+'])) {
        at += 1;
        match *option {
            "-" | "--" => break,
            "--help" | "--version" => return Invocation::Nothing,
            "--rcfile" | "--init-file" | "--emulate" => at += 1,
            long if long.starts_with("--") => {}
            short => {
                // zsh、ksh 的選項名稱可以接在 `-o` 後面；其他 shell 的每個 `o`、`O` 都另取下一個引數
                let attached = matches!(name, "zsh" | "ksh") && short.find('o').is_some_and(|i| i + 1 < short.len());
                let letters = if attached { short.split('o').next().unwrap_or_default() } else { short };
                inline |= letters.starts_with('-') && letters.contains('c');
                stdin |= letters.contains('s');
                at += letters.chars().filter(|c| matches!(c, 'o' | 'O')).count();
            }
        }
    }
    match at {
        _ if at < args.len() && inline => Invocation::Script(at),
        _ if at < args.len() && !stdin => Invocation::File(at),
        _ => Invocation::Stdin,
    }
}
