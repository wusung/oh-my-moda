//! 控制台指令的解析。

pub(super) const HELP: &str = "\
Commands:
  allow <connection>  let a connection ask to use tools; you approve each call
  stop <connection>   turn its tools off and stop what it is doing
  y <request>         run the requested tool call once
  n <request>         refuse the requested tool call
  list                show connections and waiting requests
  help                show this list";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Command {
    Allow(u64),
    Stop(u64),
    Yes(u64),
    No(u64),
    List,
    Help,
}

/// 空白行為 `None`。編號一律必填；多餘的文字視為錯誤，不猜測意思。
pub(super) fn parse(line: &str) -> Result<Option<Command>, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let command = match words.as_slice() {
        [] => return Ok(None),
        ["list"] => Command::List,
        ["help" | "?"] => Command::Help,
        [verb @ ("allow" | "stop" | "y" | "yes" | "n" | "no"), rest @ ..] => {
            let of: fn(u64) -> Command = match *verb {
                "allow" => Command::Allow,
                "stop" => Command::Stop,
                "y" | "yes" => Command::Yes,
                _ => Command::No,
            };
            let what = if matches!(*verb, "allow" | "stop") { "connection" } else { "request" };
            match rest {
                [number] => of(number.trim_start_matches('#').parse().map_err(|_| usage(verb, what))?),
                _ => return Err(usage(verb, what)),
            }
        }
        _ => return Err("Unknown command. Type \"help\" to see the commands.".to_string()),
    };
    Ok(Some(command))
}

fn usage(verb: &str, what: &str) -> String {
    format!("Add the {what} number, for example \"{verb} 1\". Type \"list\" to see the numbers.")
}

#[cfg(test)]
mod tests;
