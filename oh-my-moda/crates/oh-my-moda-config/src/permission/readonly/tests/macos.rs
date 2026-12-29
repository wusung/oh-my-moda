//! D-272：macOS 的清單。以平台參數判定，兩個平台的清單都在任何系統上測試。

use super::Fx;

fn mac() -> Fx {
    Fx { macos: true, ..Fx::new() }
}

#[test]
fn common_commands_are_read_only() {
    mac().read_only(&[
        "ls -la sub", "ls -T a.txt", "ls *.txt", "cat -n a.txt", "head -n 5 a.txt", "head -5 a.txt", "tail -n 5 a.txt", "wc -l a.txt",
        "grep -n L1 a.txt", "grep -rn L1 sub", "grep -A 2 -e L1 a.txt", "stat -f %z a.txt", "stat -x a.txt", "du -sh sub", "du -d 1 sub",
        "df -h", "date", "date -u +%s", "cut -d , -f 1 a.txt", "sort a.txt", "find . -name '*.txt'", "sed -n 1,5p a.txt", "rg -n L1 a.txt",
        "rg L1 a.txt -n", "ls | wc -l", "echo hi && pwd", "uname -a",
    ]);
}

/// 同一個選項在兩個平台是否取值不同：GNU 把後面的字詞當成值，BSD 當成檔案，反之亦然。
#[test]
fn options_with_another_meaning_check_the_path() {
    let outside = ["ls -T ../../out/o.txt", "head a.txt -n ../../out/o.txt", "grep L1 -A ../../out/o.txt a.txt"];
    mac().asks(&outside);
    // 對照：同樣的寫法指向工作目錄內的檔案時，選項在前就接受
    mac().read_only(&["ls -T a.txt", "head -n 5 a.txt", "grep -A 5 L1 a.txt"]);
    Fx::new().read_only(&["ls -T 4 a.txt", "head a.txt -n 5", "grep L1 -A 5 a.txt"]);
    Fx::new().asks(&["stat -f ../../out/o.txt"]);
}

#[test]
fn options_after_a_file_ask() {
    mac().asks(&["cat a.txt -n", "ls sub -l", "wc a.txt -l", "grep L1 -n a.txt", "tail a.txt -n 5"]);
    mac().read_only(&["cat -- a.txt", "tail -n -5 a.txt", "grep -e -x a.txt"]);
}

/// 沒有核對過的命令與選項；同樣的寫法在 Linux 是唯讀。
#[test]
fn unverified_commands_and_options_ask() {
    let commands = [
        "base64 a.txt", "md5sum a.txt", "sha256sum a.txt", "diff a.txt b.txt", "hexdump a.txt", "od a.txt", "strings a.txt", "tac a.txt",
        "file a.txt", "nl a.txt", "ps", "free", "nproc", "ls --color", "cat -A a.txt", "stat -c %s a.txt", "grep -z L1 a.txt",
        "grep --include=x -r L1 sub", "du -t 1 sub", "head -q a.txt", "wc --lines a.txt",
    ];
    mac().asks(&commands);
    Fx::new().read_only(&commands);
}

#[test]
fn setting_the_clock_asks() {
    mac().asks(&["date 0101", "date -d 0", "date -r a.txt", "date -j -f %s 0", "date -s 0101"]);
}

#[test]
fn paths_and_writes_are_still_checked() {
    mac().asks(&["cat ../../out/o.txt", "ls ../../out", "ls -LR sub", "sort -o b.txt a.txt", "uniq a.txt b.txt", "touch z", "ls > z"]);
}
