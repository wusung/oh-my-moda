//! 路徑、萬用字元與 `cd`（AC-304-06、07、17）。

use super::Fx;

#[test]
fn ac_304_06_names_that_look_like_options() {
    let fx = Fx::new();
    let odd = ["home/work/-delete", "home/work/--output=z"];
    odd.iter().for_each(|f| fx.put(f));
    fx.asks(&["find *", "sort *", "cat *", "ls *", "ls -l *", "cat -- *", "cat ?delete"]);
    fx.read_only(&["cat *.txt", "ls ./*"]);
    odd.iter().for_each(|f| std::fs::remove_file(fx.at(f)).unwrap());
    fx.read_only(&["cat *.txt", "ls *"]);
}

#[test]
fn ac_304_07_outside_paths() {
    let mut fx = Fx::new();
    fx.link(fx.at("out/o.txt"), "link");
    let fifo = std::ffi::CString::new(fx.at("home/work/sub/pipe").to_str().unwrap()).unwrap();
    // SAFETY: 有效的 C 字串。
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let outside = [
        "cat ../../out/o.txt", "cat ~/x", "cat $HOME/x", "cat link", "cat *", "cat < ../../out/o.txt", "grep -f ../../out/o.txt a.txt",
        "grep --file=../../out/o.txt a.txt", "cd sub && cat ../../../out/o.txt", "cat sub/pipe", "cat < sub/pipe", "cat sub/*", "cat /dev/null",
        "cat /proc/self/environ", "ls /", "ls ..", "ls ~", "du -sh ..", "realpath ../../out/o.txt", "test -f /etc/passwd", "ls /*", "cat ../*",
        "stat -c %s /etc/passwd", "wc ~/*", "file /etc/passwd", "cat 'sub/../../x'", "head -n 1 link", "diff a.txt link", "cat li[n]k",
    ];
    fx.asks(&outside);
    fx.read_only(&["cat sub/../a.txt", "cat sub/c.txt", "cat nosuchfile", "cat ~/work/a.txt", "cat \"$HOME/work/a.txt\"", "echo /etc/passwd ~/x"]);
    fx.extra = vec![fx.at("out")];
    fx.read_only(&["cat ../../out/o.txt", "cat link", "cd ../../out", "cat ../../out/*.txt"]);
}

/// 必須帶值的長選項會取用下一個引數，之後的才是檔案（D-270）。
#[test]
fn paths_after_a_long_option_with_a_value() {
    let fx = Fx::new();
    fx.asks(&[
        "ls -R --time-style -I ../../out", "ls --sort -w ../../out", "ls --format -I ~", "ls --indicator-style -I ../../out",
        "ls --quoting-style -T ../../out", "ls --time -w ../../out", "stat --printf -c ../../out/o.txt", "stat --cached -c ../../out/o.txt",
        "wc --total -L ../../out/o.txt",
    ]);
    fx.asks(&["ls --time-style", "ls -l --sort", "stat a.txt --printf", "wc a.txt --total"]);
    fx.read_only(&[
        "ls --time-style=iso", "ls --time-style iso", "ls --sort time", "ls --sort=time", "stat --printf '%s' a.txt", "wc --total=never a.txt",
        "ls --color -l", "ls --color sub", "du --time .",
    ]);
    fx.deny("Read(./a.txt)").asks(&["wc --total -L a.txt", "wc --total never a.txt"]);
}

#[test]
fn fr_304_12_cd() {
    let fx = Fx::new();
    std::fs::create_dir(fx.at("home/work/sub/deep")).unwrap();
    fx.link("sub/deep", "inner");
    fx.link(fx.at("out"), "away");
    fx.read_only(&["cd sub && ls", "cd sub && cat ../a.txt", "cd sub && cd .. && ls", "cd sub/deep/.. && ls", "cd sub; ls > /dev/null", "cd . && ls", "cd inner && ls", "ls && cd sub && cat c.txt"]);
    fx.asks(&[
        "cd", "cd -", "cd ..", "cd /", "cd ~", "cd away", "cd nosuch", "cd a.txt", "cd -P sub", "cd sub sub", "cd sub | ls", "cd sub && ls > z",
        "cd sub && cat < c.txt", "cat < a.txt; cd sub", "cd inner && cd ..", "cd inner/..", "ls && cd sub; cat ../a.txt; cat ../../x",
        "true && cd sub; cat ../a.txt", "command cd sub && cat < c.txt", "cd sub && cd ../.. && ls", "cd s*",
    ]);
    Fx::new().var("CDPATH", "/").asks(&["cd sub"]);
    // 從連結目錄啟動時，`cd ..` 會回到連結所在的目錄
    Fx::new().var("PWD", "/elsewhere/work").asks(&["cd sub/..", "cd sub && cd .."]);
}

#[test]
fn ac_304_17_strings_at_file() {
    let fx = Fx::new();
    std::fs::write(fx.at("home/work/opts"), "../../out/o.txt").unwrap();
    fx.read_only(&["strings a.txt", "strings ./@opts", "strings *", "strings -n 8 a.txt"]);
    fx.asks(&["strings @opts", "strings -- @opts", "strings -n @opts a.txt", "strings '@opts'"]);
    fx.put("home/work/@opts");
    fx.asks(&["strings *", "strings @*"]);
}

/// `diff` 比較目錄時會跟隨其中的連結。
#[test]
fn diff_checks_every_entry_it_would_open() {
    let fx = Fx::new();
    fx.read_only(&["diff . sub", "diff -r . sub", "diff a.txt sub"]);
    fx.link(fx.at("out/o.txt"), "sub/deep");
    fx.asks(&["diff . sub", "diff -r . sub", "diff a.txt sub", "diff . s*"]);
    fx.read_only(&["ls -R", "du", "grep -r L1 .", "rg L1", "find ."]);
}

/// 檔名不是 UTF-8、連結迴圈。
#[test]
fn names_that_cannot_be_judged() {
    use std::os::unix::ffi::OsStrExt;
    let fx = Fx::new();
    fx.link("loop", "loop");
    fx.asks(&["cat loop", "cat l*"]);
    std::fs::write(fx.at("home/work").join(std::ffi::OsStr::from_bytes(b"z\xff")), "x").unwrap();
    fx.asks(&["ls *"]);
    fx.read_only(&["ls", "cat a.txt"]);
}

/// 規則放行的命令之後，路徑可能已改變。
#[test]
fn paths_after_another_command_are_not_judged() {
    let mut fx = Fx::new();
    fx.changed = true;
    fx.read_only(&["ls", "pwd", "wc -l", "grep x", "tail -5", "echo a"]);
    fx.asks(&["cat a.txt", "ls *", "ls sub", "grep -r x", "rg x", "cat < a.txt", "cd sub"]);
}

/// 極深的路徑不判定（NFR-304-01）。
#[test]
fn very_deep_paths_are_not_judged() {
    let fx = Fx::new();
    let deep = |levels: usize| format!("ls {}", vec!["a"; levels].join("/"));
    fx.read_only(&[&deep(40)]);
    fx.asks(&[&deep(41)]);
}

/// 未加引號的萬用字元只能是檔案引數：在其他位置時，展開後多出的字詞會變成別的意思（修正輪 1 第 3 點）。
#[test]
fn wildcards_only_as_files() {
    let fx = Fx::new();
    for dir in ["p", "q"] {
        std::fs::create_dir_all(fx.at("home/work/tree").join(dir)).unwrap();
    }
    fx.link(fx.at("out/o.txt"), "tree/q/k");
    fx.asks(&[
        "diff -r -x tree/* sub", "diff -rx tree/* sub", "diff -r --exclude tree/* sub", "diff -r --exclude=* sub", "diff -X *.txt sub sub", "diff -W * a.txt b.txt",
        "cd sub && grep -r ../tree/*", "grep a* b.txt", "grep -r -- * .", "grep -e * a.txt", "grep -ea* a.txt", "grep -f *.txt a.txt",
        "grep -A ? L1 a.txt", "grep -r --include *.txt L1 .", "rg L*", "rg -g *.txt L1",
        "sort -k * a.txt", "sort -n *", "head -n * a.txt", "head -c ? a.txt", "head -* a.txt", "tail -n * a.txt", "cut -d ? -f1 a.txt", "cut -d* -f1 a.txt",
        "cut -f * a.txt", "ls -I * sub", "ls --hide=* .", "du --exclude * .", "du -X * .", "stat -c * a.txt", "fold -w * a.txt", "nl -s * a.txt",
        "od -A ? a.txt", "od -w* a.txt", "paste -d ? a.txt", "strings -n ? a.txt", "tac -s ? a.txt", "cmp -n ? a.txt b.txt", "hexdump -e * a.txt",
        "hexdump -f * a.txt", "realpath --relative-to=s* a.txt", "comm --output-delimiter=* a.txt b.txt", "find . -name *.txt", "find s*", "sed -n *p a.txt",
        "sed -n 1p *.txt", "jq .[0] a.txt", "jq . *.txt", "echo *", "test -f *", "base64 *", "uniq *", "df *", "file *", "printf * a", "date +*",
    ]);
    fx.read_only(&[
        "grep 'a*' a.txt", "grep \"L[0-9]\" *.txt", "grep L\\* a.txt", "find . -name '*.txt'", "grep -r L1 s*", "grep -rn --include='*.txt' L1 .", "grep -e L1 *.txt",
        "grep -c L1 -- *.txt", "grep *.txt -e L1", "cat *.txt", "diff -x '*.o' a* b*", "cut -d '*' -f1 *.txt", "ls -I '*.o' s*", "head -n 1 *.txt", "wc -l s*/*.txt",
    ]);
}

/// D-271：`grep` 的檔名篩選選項在 `=` 之後可以有未加引號的萬用字元；展開結果都是同一個選項。
#[test]
fn d271_grep_filters_accept_wildcards_after_the_equals_sign() {
    let fx = Fx::new();
    let filters = [
        "grep -r --include=*.txt L1 .", "grep -rn L1 --include=*.txt .", "grep -r --exclude=?.txt L1 sub", "grep -r --exclude-dir=[st]* L1 .",
        "grep -r L1 . --include=*.txt --exclude=b*", "grep --include=* L1 a.txt", "cd sub && grep -r --include=*.txt L1 ..",
    ];
    fx.read_only(&filters);
    // 展開成好幾個引數
    for name in ["--include=a.txt", "--include=b.txt", "--exclude=b", "--exclude-dir=s"] {
        fx.put(&format!("home/work/{name}"));
    }
    fx.read_only(&filters);
    fx.asks(&[
        "grep -r L1 *", "grep -r L1 -*", "grep -r --incl*=a.txt L1 .", "grep -r --include*=a.txt L1 .", "grep -r --includ?=a.txt L1 .", "grep -r --includ=*.txt L1 .",
        "grep -r --include *.txt L1 .", "grep -r --regexp=* .", "grep -r --file=* .", "grep -r --context=* L1 .", "grep -r --color=* L1 .",
        "grep -r -- --include=* .", "grep -r -e --include=* .", "grep -r --regexp --include=* .", "grep -r --include=*.txt * .",
        "grep -r --include=*.txt L1 ../../out", "grep -r --include=*.txt L1 ..", "grep --include=*.txt L1 ../../out/o.txt", "grep -R --include=*.txt L1 .",
        "grep -r --include=*$X L1 .", "rg --include=*.txt L1", "diff -r --exclude=* sub sub", "du --exclude=* .", "ls --hide=* .",
    ]);
}

/// D-271：展開結果的路徑照樣檢查。設了 `POSIXLY_CORRECT` 時，樣式之後的選項會被當成檔案讀取。
#[test]
fn d271_expanded_filters_are_still_checked_as_paths() {
    let fx = Fx::new();
    let command = ["grep L1 a.txt --include=l*"];
    fx.read_only(&command);
    fx.link(fx.at("out/o.txt"), "--include=link");
    fx.asks(&command);
    fx.read_only(&["grep L1 a.txt --include=a*"]);

    let fx = Fx::new().deny("Read(./sub/c.txt)");
    fx.asks(&["grep -r --include=*.rs L1 .", "grep -r --exclude=*.txt L1 sub"]);
    fx.read_only(&["grep --include=*.rs L1 a.txt"]);
    let fx = Fx::new().deny("Read(!../x)");
    fx.asks(&["grep --include=*.rs L1 a.txt"]);
    fx.read_only(&["grep --include='*.rs' L1 a.txt"]);
}
