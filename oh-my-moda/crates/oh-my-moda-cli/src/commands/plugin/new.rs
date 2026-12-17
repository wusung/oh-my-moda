use crate::*;

/// `new` 是 `init` 的別名，直接複用 init 的 scaffold 邏輯。
pub(crate) fn run(name: String, directory: Option<String>, description: Option<String>, author: Option<String>) {
    println!("Creating new plugin project (alias for init)");
    super::init::run(name, directory, description, author);
}
