//! 內建命令不得改變後面命令的環境（D-172 修正輪 2）。

use super::Fx;

/// 在 bash 或 dash 會把 PATH 改成 `3` 的寫法；lead 以真實 shell 實測，`allow` 的測試也使用。
#[rustfmt::skip]
pub(crate) const SETS_PATH: [&str; 19] = [
    "printf 'abc%n' PATH", "printf '%s%n' abc PATH", "printf -- 'abc%n' PATH", "printf 'abc%5n' PATH", "[[ PATH=3 -eq 0 ]]", "[[ 1 -eq PATH=3 ]]",
    "test -v 'a[PATH=3]'", "[ -v 'a[PATH=3]' ]", "echo $((PATH=3))", ": $((PATH=3))", "true >x$((PATH=3))", "true </dev/null$((PATH=3))", "echo ${x[PATH=3]}",
    "echo ${PATH:PATH=3:1}", "echo \"$[PATH=3]\"", "echo {PATH}</dev/null", "exec {PATH}</dev/null", "echo \"${x[PATH=3]}\"", "[[ -v a[PATH=3] ]]",
];

#[test]
fn nothing_that_sets_path_is_read_only() {
    let commands: Vec<String> = SETS_PATH.iter().flat_map(|c| [c.to_string(), format!("{c}; ls"), format!("{c} && ls"), format!("ls | {c}; ls")]).collect();
    Fx::new().asks(&commands.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
fn printf_formats() {
    let fx = Fx::new();
    fx.read_only(&[
        "printf '%s\\n' x", "printf '%5.2f\\n' 3.14", "printf '%d%%\\n' 5", "printf -- '%s' x", "printf hi", "printf \"%-10s|%05d\\n\" a 1", "printf '%x %X %o %u %i %c %b %e %g' 1",
        "printf '\\033[31m%s\\033[0m\\n' x", "printf '\\\\%s\\t\"' x", "printf '%s\\n' '%n' PATH", "printf ''", "printf",
    ]);
    fx.asks(&[
        "printf '%hhn' PATH", "printf '%ln' PATH", "printf '%-n' PATH", "printf '%.3n' PATH", "printf '%*n' 3 PATH", "printf '%#0 +n' PATH", "printf \"%n\" PATH", "printf %n PATH",
        "printf %''n PATH", "printf '%%%n' PATH", "printf '\\%n' PATH", "printf '\\\\%n' PATH", "printf '\\045n' PATH", "printf '\\45n' PATH", "printf '\\x25n' PATH", "printf '\\u0025n' PATH",
        "printf '%' x", "printf '%5' x", "printf '%y' x", "printf '%1$n' PATH", "printf '%(%n)T' 1", "printf 'a\\' x", "printf $HOME x", "printf ~ x", "printf -v PATH x",
    ]);
    // `--` 之後的 `-v` 是格式字串
    fx.read_only(&["printf -- -v PATH"]);
}

/// 設有看不懂的 `Read(…)` 規則時，萬用字元讀取同樣無法確定（FR-304-19）。
#[test]
fn wildcards_with_an_unclear_read_rule() {
    let sweeping = ["cat *.txt", "head *", "grep L1 *", "wc -l a*", "ls && cat *.txt"];
    Fx::new().read_only(&sweeping);
    Fx::new().deny("Read(!x)").read_only(&sweeping); // 只有例外：不擋任何檔案（SA-322）
    for rule in ["Read(!../x)", "Read(secret.txt"] {
        let fx = Fx::new().deny(rule);
        fx.asks(&sweeping);
        fx.read_only(&["ls *", "stat *", "cat a.txt", "ls | head -3"]);
    }
}
