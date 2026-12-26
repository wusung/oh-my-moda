//! 走訪一段命令文字的每一種讀法；最外層的命令與 `-c` 腳本共用。之後才計算或執行的命令也要判定
//! （D-225）：`x='a[$(rm -rf /)]'; ((x))`、`eval 'touch .git/x'`。
//!
//! `sh` 依系統而定，可能是 dash，也可能是 bash；兩者解讀不同時都要判定。

use std::path::Path;
use std::rc::Rc;

use super::ampersand::split;
use super::walk::{run, Place, State, Visitor};
use crate::bash_script::{readings, Item, ShellKind, ShellWord, Simple};
use crate::permission_rules::bash::{hidden, runs_text, Hidden};

/// 沒有完整判定的部分。
pub(in crate::permission) struct Unread {
    /// 命令本身無法解析，或內容太多。
    pub command: bool,
    /// 解析不了、但可能執行 `rm` 的文字。
    pub removal: Option<String>,
}

/// 走訪整個命令的每一種讀法，再走訪其中之後才執行的命令。
pub(in crate::permission) fn visit(visitor: &mut dyn Visitor, command: &str, shell: ShellKind, cwd: &Path, home: Option<&Path>) -> Unread {
    visit_from(visitor, command, shell, &State::new(cwd, home), &|_| {})
}

/// 同 [`visit`]，從 `start` 的狀態開始；`restore` 在走訪前調整解析結果。
pub(super) fn visit_from(visitor: &mut dyn Visitor, command: &str, shell: ShellKind, start: &State, restore: &dyn Fn(&mut [Item])) -> Unread {
    let readings = readings(command, shell);
    let script = start.nest > 0;
    // 最外層已經連同 `-c` 腳本一起看過；展開後內容不同的才再看
    let mut hidden = if script && start.searched.contains(command) { Hidden::default() } else { hidden(command, &readings, shell, script) };
    let searched = if script { start.searched.clone() } else { Rc::new(std::mem::take(&mut hidden.searched)) };
    let unparsed = readings.iter().any(|r| r.parsed.is_err());
    let mut commands: Vec<Vec<Item>> = readings.into_iter().map(|r| r.items).collect();
    for (list, posix) in [(&mut commands, shell == ShellKind::Sh), (&mut hidden.items, shell == ShellKind::Sh || hidden.posix)] {
        list.iter_mut().for_each(|items| restore(items));
        if posix {
            let more: Vec<_> = list.iter().filter_map(|items| split(items)).collect();
            list.extend(more);
        }
    }
    let mut recorder = Recorder { visitor, places: Vec::new() };
    let mut states = Vec::new();
    for items in &commands {
        let mut state = start.clone();
        state.searched = searched.clone();
        state.define(items);
        run(&mut recorder, items, &mut state);
        states.push(state);
    }
    let Recorder { visitor, places } = recorder;
    if !hidden.items.is_empty() {
        for state in states {
            // 不知道何時執行：曾經所在的目錄都算，變數的內容不採用
            let state = state.at_any_time(&places);
            for items in &hidden.items {
                let mut state = state.clone();
                state.define(items);
                run(visitor, items, &mut state);
            }
        }
    }
    Unread { command: hidden.gave_up || unparsed, removal: hidden.removal }
}

/// 記下每一段命令執行時的目錄。
struct Recorder<'v> {
    visitor: &'v mut dyn Visitor,
    places: Vec<Place>,
}

impl Visitor for Recorder<'_> {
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

    fn unread(&mut self, script: &str, contents: Option<&str>) {
        self.visitor.unread(script, contents);
    }

    fn finished(&self) -> bool {
        self.visitor.finished()
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(crate) mod tests;
