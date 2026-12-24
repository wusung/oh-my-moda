use crate::args::InitArgs;

/// `new` 是 `init` 的別名，直接複用 init 的 scaffold 邏輯。
pub(crate) fn run(args: InitArgs) {
    println!("Creating new plugin project (alias for init)");
    super::init::run(args);
}
