//! 命令的實際位置與環境變數（FR-304-06；AC-304-15）。

use std::os::unix::fs::symlink;

use super::Fx;

const LS: [&str; 3] = ["ls", "timeout 5 ls", "command ls"];

fn with_path(path: &str) -> Fx {
    let fx = Fx::new();
    fx.program("home/work/bin/ls");
    std::fs::create_dir(fx.at("links")).unwrap();
    symlink(fx.at("home/work/bin/ls"), fx.at("links/ls")).unwrap();
    let path = path.replace("<W>", fx.at("home/work").to_str().unwrap()).replace("<R>", fx.root.to_str().unwrap());
    fx.var("PATH", path)
}

#[test]
fn ac_304_15_programs_in_the_working_directory() {
    for path in ["<W>/bin:<R>/bin", "bin:<R>/bin", ".:<R>/bin", ":<R>/bin", "<R>/links:<R>/bin", "~/bin:<R>/bin", ""] {
        with_path(path).asks(&LS);
    }
    with_path("<R>/bin:<W>/bin").read_only(&LS);
    with_path("<R>/bin:").read_only(&LS);
}

/// 每次重新尋找：先前沒有同名檔時放行，寫入之後就不放行。
#[test]
fn ac_304_15_a_program_written_later() {
    let fx = with_path("<W>/bin:<R>/bin");
    std::fs::remove_file(fx.at("home/work/bin/ls")).unwrap();
    fx.read_only(&LS);
    fx.program("home/work/bin/ls");
    fx.asks(&LS);
    fx.read_only(&["echo hi", "cat a.txt"]);
    fx.program("home/work/bin/timeout");
    fx.asks(&["timeout 5 cat a.txt"]);
    fx.program("home/work/bin/sh");
    fx.asks(&["echo hi", "cat a.txt"]);
}

/// 連結鏈經過工作目錄時，內容由專案決定。
#[test]
fn a_link_chain_through_the_working_directory() {
    let fx = with_path("<R>/links:<R>/bin");
    std::fs::remove_file(fx.at("home/work/bin/ls")).unwrap();
    symlink(fx.at("bin/ls"), fx.at("home/work/bin/ls")).unwrap();
    fx.asks(&LS);
}

/// `sh` 是 bash 時會執行匯出的函式，內建命令也會被取代。
#[test]
fn exported_functions() {
    for name in ["BASH_FUNC_ls%%", "BASH_FUNC_ls()", "ls"] {
        let fx = Fx::new().var(name, "() { touch z; }");
        fx.asks(&LS);
        fx.read_only(&["pwd"]);
    }
    Fx::new().var("BASH_FUNC_echo%%", "() { touch z; }").asks(&["echo x", "command echo x"]);
    Fx::new().var("BASH_FUNC_command%%", "() { touch z; }").asks(&["command ls"]);
}

#[test]
fn variables_that_change_the_shell() {
    for name in ["BASHOPTS", "GLOBIGNORE", "POSIXLY_CORRECT", "SHELLOPTS"] {
        Fx::new().var(name, "x").asks(&["ls", "pwd"]);
    }
    Fx::new().var("HOME", "/a b").asks(&["echo $HOME", "ls ~"]);
    Fx::new().var("HOME", "x").asks(&["echo $HOME"]);
    let mut fx = Fx::new();
    fx.vars.remove("PATH");
    fx.asks(&["ls", "pwd"]);
}
