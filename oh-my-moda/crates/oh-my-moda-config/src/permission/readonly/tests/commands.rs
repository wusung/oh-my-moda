//! REQ-304 R1～R10 與命令清單（AC-304-01、05、18）。

use super::Fx;

#[test]
fn ac_304_01_r1_read_only() {
    Fx::new().read_only(&[
        "ls", "cat a.txt", "echo hi", "printf '%s\\n' hi", "pwd", "head a.txt", "tail a.txt", "grep L1 a.txt", "wc a.txt", "stat a.txt",
        "du", "diff a.txt b.txt", "cut -c1 a.txt", "tr a b", "nl a.txt", "tac a.txt", "rev a.txt", "cmp a.txt b.txt", "comm a.txt b.txt",
        "paste a.txt b.txt", "fold a.txt", "basename /x/y", "dirname /x/y", "realpath a.txt", "readlink a.txt", "md5sum a.txt",
        "sha256sum a.txt", "sha1sum a.txt", "od a.txt", "hexdump a.txt", "strings a.txt", "base64 -d a.txt", "base64 a.txt", "seq 3", "df",
        "free", "uptime", "nproc", "whoami", "id", "uname", "true", "false", "sleep 1", "test -f a.txt", "[ -f a.txt ]", "type ls", "cd sub",
    ]);
}

#[test]
fn ac_304_01_r1_asks() {
    Fx::new().asks(&[
        "awk '{print}' a.txt", "env", "printenv", "less a.txt", "more a.txt", "xxd a.txt", "command -v ls", "export", "alias", "tee z",
        "touch z", "mkdir z", "tar tf a.tar", "make -n", "npm ls", "top", "gh pr list", "nosuchcommand", "pwd -P", "printf -v x y",
    ]);
}

#[test]
fn ac_304_01_r2_find() {
    let fx = Fx::new();
    fx.read_only(&[
        "find . -name '*.txt'", "find . -type f", "find . -maxdepth 1", "find . -newer a.txt", "find . -printf '%p\\n'", "find", "find sub",
        "find . \\( -name a -o -name b \\) -prune -o -print", "find . ! -name x -print0",
    ]);
    fx.asks(&[
        "find . -delete", "find . -exec rm {} \\;", "find . -execdir ls ';'", "find . -ok ls ';'", "find . -fprint z", "find . -fls z",
        "find . -fprintf z x", "find . -fprint0 z", "find -L .", "find -H .", "find -files0-from a.txt", "find . -newer ../../out/o.txt",
        "find ../..", "find . -name", "find . -name x -delete", "find . -name x sub", "find . -follow",
    ]);
}

#[test]
fn ac_304_01_r3_r4_sort_and_uniq() {
    let fx = Fx::new();
    fx.read_only(&["sort a.txt", "sort -n a.txt", "sort -u a.txt", "sort -rn a.txt", "ls | uniq", "ls | uniq -c", "ls | uniq -cd"]);
    fx.asks(&[
        "sort a.txt -o z", "sort a.txt -oz", "sort -noz a.txt", "sort --output=z a.txt", "sort --outp=z a.txt", "sort -T sub a.txt",
        "sort --compress-program=touch a.txt", "sort -k 1 a.txt", "sort -t : a.txt", "sort --files0-from=a.txt", "uniq a.txt", "uniq a.txt z",
        "uniq - z",
    ]);
}

#[test]
fn ac_304_01_r5_sed() {
    let fx = Fx::new();
    fx.read_only(&[
        "sed -n 1p a.txt", "sed -n '1,2p' a.txt", "sed -n '1p;2p' a.txt", "ls | sed s/a/b/", "ls | sed 's/[0-9]*/x/g'", "ls | sed -n 's/a/b/p'",
        "ls | sed 's/a\\/b/c/2'",
    ]);
    fx.asks(&[
        "sed s/a/b/ a.txt", "sed -i s/a/b/ a.txt", "sed 'w z' a.txt", "sed -e 1p a.txt", "sed -n '/L/p' a.txt", "sed -n '$p' a.txt",
        "sed -n 1p a.txt -i", "sed -n 1p -- a.txt", "sed -n 's/L/x/w z' a.txt", "ls | sed 's/a/touch z/e'", "ls | sed 's/a/b/w z'",
        "ls | sed 's/a/b/;w z'", "ls | sed 's/a/b/\nw z'", "ls | sed 's/[/]/b/w z'", "ls | sed 's|a|b|'", "ls | sed 's/a/b/ge'",
        "ls | sed e", "ls | sed -f a.txt", "ls | sed --expression=e", "sed", "sed -n", "sed -n '1p;w z' a.txt", "sed -n 1e a.txt",
    ]);
}

#[test]
fn ac_304_01_r6_rg() {
    let fx = Fx::new();
    fx.read_only(&["rg L1", "rg -n L1", "rg -l L1", "rg -i L1", "rg -g '*.txt' L1", "rg L1 sub", "rg -t rust -A 2 L1", "rg --hidden L1"]);
    fx.asks(&["rg --pre cat L1", "rg --pre=cat L1", "rg --files", "rg -L L1", "rg --follow L1", "rg -f a.txt", "rg -z L1", "rg L1 *.txt"]);
    Fx::new().var("RIPGREP_CONFIG_PATH", "rc").asks(&["rg L1"]);
}

#[test]
fn ac_304_01_r7_date_hostname_which_file() {
    let fx = Fx::new();
    fx.read_only(&["date", "date +%s", "date -d now", "date -u +%F", "hostname", "which node", "which -a node", "file a.txt", "file -b --mime-type a.txt"]);
    fx.asks(&[
        "date -s 1", "date --s=1", "date --set=1", "date 010100002030", "date -d", "date -f a.txt", "date -r a.txt", "hostname x",
        "hostname -F a.txt", "which -i ls", "which --read-functions ls", "file -m a.txt a.txt", "file -C", "file -f a.txt", "tree -o z",
    ]);
}

#[test]
fn ac_304_01_r8_r9_ps_and_versions() {
    let fx = Fx::new();
    fx.read_only(&["ps", "ps aux", "ps -ef", "node --version", "python3 --version"]);
    fx.asks(&[
        "ps auxe", "ps aux -e", "ps e", "ps -E", "ps -oenviron", "git --version", "npm --version", "cargo --version", "python3 -V", "node -v",
        "python3 --version a.txt", "python3 a.txt", "node -e 1",
    ]);
}

/// 差異表：CC 放行，這裡第一版不納入；`jq` 在清單內。
#[test]
fn ac_304_01_r10() {
    let fx = Fx::new();
    fx.read_only(&["jq . a.txt", "ls | jq -r .a", "jq -rc '.a[]' a.txt"]);
    fx.asks(&[
        "column a.txt", "man ls", "docker ps", "docker images", "docker logs x", "docker inspect x", "ss", "lsof", "netstat", "history",
        "ls | xargs echo", "ls | xargs grep x", "ls | xargs wc", "docker -H x ps", "docker exec x ls", "ls | xargs cat", "ls | xargs rm",
        "ls | xargs -n1 echo", "jq env", "jq '$ENV.HOME'", "jq 'import \"a\" as a; .'", "jq 'include \"a\"; .'", "jq input_filename a.txt",
        "jq -f a.txt", "jq --slurpfile a ../../out/o.txt .", "jq . ../../out/o.txt",
    ]);
}

/// 未列入 git 清單的子命令，以及 `--` 之前的選項，照原流程詢問（見 `git.rs`）。
#[test]
fn git_unlisted_subcommands_still_asks() {
    Fx::new().asks(&["git ls-remote", "git -C . status", "git --no-pager status", "git push", "git commit -m x"]);
}

/// 共用的選項解析不能因 git 的 `=` 限制而退步：以 `--名稱 值` 取值的既有命令仍放行。
#[test]
fn long_value_with_separate_argument_still_read_only() {
    Fx::new().read_only(&["head --lines 5 a.txt", "grep --max-count 3 L1 a.txt", "cut --fields 1 a.txt"]);
}

#[test]
fn ac_304_18_grep_options() {
    let fx = Fx::new();
    fx.read_only(&[
        "grep -rn x .", "grep -rn L1", "grep -c L1 a.txt", "grep -e L1 -A2 a.txt", "grep --ignore-case --file=a.txt b.txt", "grep -f a.txt b.txt",
        "grep -rn --include='*.txt' L1 .", "grep -rn L1 '--include=*.txt' .", "grep -m 1 --color=auto L1 a.txt", "grep /etc/passwd a.txt",
    ]);
    fx.asks(&[
        "grep --filter='*:touch z' L1 a.txt", "grep --pager=cat L1 a.txt", "grep --view=cat L1 a.txt", "grep --config=a.txt L1 a.txt",
        "grep --save-config L1", "grep -R L1 .", "grep --dereference-recursive L1 .", "grep --exclude-from=a.txt L1 a.txt", "grep -Ocat L1",
        "grep --fil=../../out/o.txt a.txt", "grep -rf ../../out/o.txt .", "grep -e x /etc/passwd",
    ]);
    Fx::new().var("GREP_OPTIONS", "-R").asks(&["grep L1 a.txt"]);
}

/// `-o` 不取值，後面的路徑是要讀取的檔案。
#[test]
fn strings_o_takes_no_value() {
    let fx = Fx::new();
    fx.read_only(&["strings -o a.txt", "strings -ao a.txt", "strings -o -n 3 a.txt", "strings -t x a.txt"]);
    fx.asks(&[
        "strings -o ../../out/o.txt", "strings -o /etc/passwd", "strings -ao ../x", "strings -oa ../../out/o.txt", "strings -o ~/x",
        "strings -o ../../out/o.txt a.txt", "strings -n 3 -o ../../out/o.txt",
    ]);
    fx.deny("Read(./a.txt)").asks(&["strings -o a.txt"]);
}

/// 會寫檔、執行程式，或從檔案讀入清單的旗標。
#[test]
fn excluded_options() {
    let fx = Fx::new();
    fx.read_only(&["head -20 a.txt", "head -n 20 a.txt", "tail -n +2 a.txt", "wc -l *.txt", "ls -la", "du -sh .", "od -An -tx1 a.txt", "du -X a.txt", "cut -d / -f1 a.txt"]);
    fx.asks(&[
        "du --files0-from=a.txt", "wc --files0-from=a.txt", "wc --files0=a.txt", "diff -l a.txt b.txt", "diff --paginate a.txt b.txt",
        "diff --pag a.txt b.txt", "md5sum -c a.txt", "sha256sum --check a.txt", "ls --unknown", "ls -lj", "du -L", "du --dereference",
        "ls -RL", "ls -L -R", "ls --recursive --dereference", "du -X ../../out/o.txt", "hexdump -f ../../out/o.txt a.txt",
        "test -v a", "[ -v 'a[$(touch z)]' ]", "test a == b", "[ -f a.txt", "test -R a",
    ]);
}
