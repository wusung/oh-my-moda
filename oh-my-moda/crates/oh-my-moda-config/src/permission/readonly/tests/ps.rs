//! `ps` 只放行列舉的寫法（REQ-304「`ps` 的條件」，PM 2026-12-24 最終裁決）。
//! 以真正的 `ps` 核對見 `real_programs/ps.rs`。

use super::Fx;

/// 實測會列出其他行程的環境變數。
#[test]
fn ac_304_22_forms_that_show_environments() {
    Fx::new().asks(&[
        "ps -auxe", "ps -axe", "ps -ax -e", "ps -ax -ef", "ps -auxwwe", "ps -xe", "ps -ewwx", "ps -ux -e", "ps -e -x", "ps -ef -x",
        "ps -xf -e", "ps --sort=pid -xe", "ps auxe", "ps aux -e", "ps e", "ps -p 1 e",
        // 有控制終端機時才看得到
        "ps -eg", "ps -eh", "ps -en", "ps -es", "ps -et", "ps -eu", "ps -ev", "ps -eS", "ps -eX", "ps -ef -o cmd", "ps -efo pid,args",
        "ps -e -o args -f", "ps -E", "ps -o environ", "ps -oenviron", "ps -eo pid,environ",
    ]);
}

/// 沒有列舉的寫法一律詢問，不論實際上會不會列出。
#[test]
fn ac_304_22_other_forms() {
    Fx::new().asks(&[
        "ps -aux", "ps -ax", "ps -eo pid,args", "ps -o pid", "ps -ef -p 1", "ps -p 1 -e", "ps aux --sort=-%cpu", "ps -ef --forest", "ps --help",
        "ps -f aux", "ps aux -f", "ps -p 1 aux", "ps -u root", "ps -C node", "ps -t pts/1", "ps -g 1", "ps U root", "ps 1", "ps -1", "ps axo pid",
        "ps -p", "ps -p x", "ps -p ''", "ps -p 1,", "ps -p 1 2", "ps -p1", "ps -fp 1", "ps -f -p", "ps -", "ps --", "ps ''", "ps aux ''",
        "ps -ef ww", "ps -ely","ps -eZ", "ps -eM", "ps -ec", "ps -em", "ps -eT", "ps -T", "ps -N", "ps -'e x'", "ps -eé", "ps -ef *",
    ]);
}

#[test]
fn ac_304_22_read_only_forms() {
    Fx::new().read_only(&[
        "ps", "ps aux", "ps ax", "ps auxww", "ps aux ww", "ps axjf", "ps -elf", "ps -ef", "ps -e", "ps -A", "ps -e -f", "ps -eF", "ps -eLf", "ps -ejH", "ps -eww",
        "ps -p 1", "ps -p 1,2", "ps -f -p 1", "ps -p 1 -f", "ps -ef | grep node",
    ]);
}

/// 這些變數會改變 `ps` 解析引數的方式；空值也算。
#[test]
fn ac_304_22_variables_that_change_ps() {
    for (name, value) in [("PS_PERSONALITY", "bsd"), ("CMD_ENV", "old"), ("I_WANT_A_BROKEN_PS", "1"), ("PS_FORMAT", "pid,args"), ("UNIX95", "1")] {
        for value in [value, ""] {
            Fx::new().var(name, value).asks(&["ps -ef", "ps aux", "ps"]);
        }
    }
}
