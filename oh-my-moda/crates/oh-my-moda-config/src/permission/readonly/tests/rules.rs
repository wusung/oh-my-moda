//! `Read(路徑)` 規則（FR-304-15、19；AC-304-20）。

use super::Fx;

const SWEEPING: [&str; 11] = [
    "grep -r L1 .", "grep -rn L1", "rg L1", "cat s*.txt", "cat *.txt", "head -5 *", "wc -l *.txt", "diff -r . sub", "diff . sub",
    "cd sub && grep -r L1 ..", "ls && cat *.txt",
];

fn with_secret() -> Fx {
    let fx = Fx::new();
    fx.put("home/work/secret.txt");
    fx
}

#[test]
fn ac_304_20_sweeping_reads_without_rules() {
    with_secret().read_only(&SWEEPING);
}

#[test]
fn ac_304_20_deny_and_ask() {
    let mut fx = with_secret().deny("Read(./secret.txt)");
    for _ in 0..2 {
        fx.asks(&SWEEPING);
        fx.asks(&["grep -r L1 sub", "grep -r L1 s*", "cat secret.txt", "cat < secret.txt", "grep -f secret.txt a.txt", "rev secret.txt", "cat [a-z]*"]);
        fx.read_only(&["ls", "ls *", "find . -name '*.txt'", "cat a.txt", "grep L1 a.txt", "ls | head -3", "ls | rg L1", "du", "stat *", "cat a*.txt"]);
        // 第二輪改用 ask
        fx.permissions.ask = std::mem::take(&mut fx.permissions.deny);
    }
}

#[test]
fn ac_304_20_where_the_rule_can_reach() {
    let fx = with_secret().deny("Read(//<P>/secret.txt)");
    fx.asks(&["grep -r L1 .", "rg L1", "cat *.txt", "cd sub && grep -r L1 .."]);
    fx.read_only(&["grep -r L1 sub", "rg L1 sub", "cd sub && rg L1"]);
    for rule in ["Read(**/*.pem)", "Read(secret.txt)", "Read(sub/**)", "Read(./sub/**)", "Read(**/*.env)", "Read(~/work/**)", "Read(//**)", "Read(a/../b)", "Read(!x)", "Read(/tmp/../x)"] {
        with_secret().deny(rule).asks(&["grep -r L1 .", "rg L1", "grep -r L1 sub", "diff . sub"]);
    }
    for rule in ["Read(~/.ssh/**)", "Read(//etc/**)", "Read(~/x)", "Read", "Read(*)", "Edit(./secret.txt)", "Bash(rm *)"] {
        with_secret().deny(rule).read_only(&SWEEPING);
    }
    // 三層以上的規則只比對起點下的該位置
    with_secret().deny("Read(sub/k/**)").read_only(&["cat *.txt"]);
    with_secret().deny("Read(other/k/**)").read_only(&["grep -r L1 sub"]);
    with_secret().deny("Read(other/k/**)").asks(&["grep -r L1 ."]);
}

/// 經符號連結讀到被 deny 的檔案，或規則寫的是連結。
#[test]
fn links_to_denied_files() {
    let fx = with_secret().deny("Read(//<P>/secret.txt)");
    fx.link("secret.txt", "alias.md");
    fx.link("../secret.txt", "sub/alias.md");
    fx.asks(&["cat *.md", "cat alias.md", "cat sub/*", "diff bin sub"]);
    let fx = with_secret().deny("Read(//<P>/alias/**)");
    fx.link("sub", "alias");
    fx.asks(&["cat sub/*", "grep -r L1 sub", "grep -r L1 alias"]);
}
