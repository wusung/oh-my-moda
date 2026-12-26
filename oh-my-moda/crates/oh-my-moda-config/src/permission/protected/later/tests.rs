//! 差異測試用：受保護路徑等判定會檢查到哪些指令。

use std::path::Path;

use super::visit;
use crate::bash_script::{ShellKind, ShellWord, Simple};
use crate::permission::protected::walk::{State, Visitor};

#[derive(Default)]
struct Names(Vec<String>);

impl Visitor for Names {
    fn redirects(&mut self, _: &Simple, _: &State) {}

    fn command(&mut self, name: &str, _: &[ShellWord], _: &State, _: Option<&ShellWord>) {
        self.0.push(name.to_string());
    }

    fn opaque(&mut self, cmd: &Simple) {
        self.0.extend(cmd.words.iter().map(ShellWord::text));
    }
}

/// 走訪到的指令名稱。
pub(crate) fn visited(command: &str, shell: ShellKind) -> Vec<String> {
    let mut names = Names::default();
    visit(&mut names, command, shell, Path::new("/"), None);
    names.0
}
