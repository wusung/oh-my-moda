//! 之後才計算或執行的命令也要判定（D-225）：`x='a[$(rm -rf /)]'; ((x))`、`eval 'touch .git/x'`。

use std::path::Path;

use super::walk::{run, Place, State, Visitor};
use crate::bash_script::{readings, ShellKind, ShellWord, Simple};
use crate::permission_rules::bash::{hidden, runs_text};

/// 沒有完整判定的部分。
pub(in crate::permission) struct Unread {
    /// 命令本身無法解析，或內容太多。
    pub command: bool,
    /// 解析不了、但可能執行 `rm` 的文字。
    pub removal: Option<String>,
}

/// 走訪整個命令的每一種讀法，再走訪其中之後才執行的命令。
pub(in crate::permission) fn visit<V: Visitor>(visitor: &mut V, command: &str, shell: ShellKind, cwd: &Path, home: Option<&Path>) -> Unread {
    let readings = readings(command, shell);
    let mut recorder = Recorder { visitor, places: Vec::new() };
    let mut states = Vec::new();
    for reading in &readings {
        let mut state = State::new(cwd, home);
        run(&mut recorder, &reading.items, &mut state);
        states.push(state);
    }
    let hidden = hidden(command, &readings, shell);
    let Recorder { visitor, places } = recorder;
    if !hidden.items.is_empty() {
        for state in states {
            // 不知道何時執行：曾經所在的目錄都算，變數的內容不採用
            let state = state.at_any_time(&places);
            hidden.items.iter().for_each(|items| run(visitor, items, &mut state.clone()));
        }
    }
    Unread { command: hidden.gave_up || readings.iter().any(|r| r.parsed.is_err()), removal: hidden.removal }
}

/// 記下每一段命令執行時的目錄。
struct Recorder<'v, V> {
    visitor: &'v mut V,
    places: Vec<Place>,
}

impl<V: Visitor> Visitor for Recorder<'_, V> {
    fn redirects(&mut self, cmd: &Simple, state: &State) {
        // `SRC=$(cd "$1" && pwd)` 的目錄只影響子 shell；其中沒有計算或執行文字時，不當成無法得知
        let runs = state.dirs.contains(&None) && runs_text(cmd);
        for place in &state.dirs {
            if (place.is_some() || runs) && !self.places.contains(place) {
                self.places.push(place.clone());
            }
        }
        self.visitor.redirects(cmd, state);
    }

    fn command(&mut self, name: &str, args: &[ShellWord], state: &State, chdir: Option<&ShellWord>) {
        self.visitor.command(name, args, state, chdir);
    }

    fn opaque(&mut self, cmd: &Simple) {
        self.visitor.opaque(cmd);
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(crate) mod tests;
