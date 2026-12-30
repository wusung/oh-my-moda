//! 唯讀命令清單（FR-304-09）。新增命令：依字母序加一筆；macOS 另有一份（`macos`），沒列入的在 macOS 會詢問。
//!
//! 選項依 GNU 手冊列出不會寫檔、執行程式，也不會從檔案讀入路徑或選項的；沒列出的一律詢問。

use super::files::Scope;
use super::git;
use super::options::{Parsed, Spec};
use super::{ps, special, Checked};
use crate::bash_script::ShellWord;

pub(super) mod macos;

pub(super) enum Args {
    /// 引數不是路徑，也沒有會寫檔的選項。
    Free,
    /// 選項加檔案。
    Files(Spec),
    /// 選項、樣式加檔案；可遞迴。
    Search(Spec),
    /// 自己的語法。
    Own(fn(&[ShellWord], &Scope) -> Checked),
}

pub(super) struct Row {
    pub name: &'static str,
    pub args: Args,
    /// 接受未加引號的萬用字元。
    pub glob: bool,
    /// 會讀取檔案內容，適用 `Read(路徑)` 規則。
    pub reads: bool,
    /// dash 與 bash 都是內建命令，不查 PATH；引數由 `builtins` 檢查。
    pub builtin: bool,
    /// 設定後會改變行為的環境變數。
    pub env: &'static [&'static str],
    /// [`Args::Files`] 的附加條件。
    pub check: fn(&Parsed, &Scope) -> Checked,
}

const BASE: Row = Row { name: "", args: Args::Free, glob: false, reads: false, builtin: false, env: &[], check: special::anything };

/// 引數不是路徑。
const fn free(name: &'static str) -> Row {
    Row { name, ..BASE }
}

/// 只列名稱或屬性，不讀內容。
const fn lists(name: &'static str, spec: Spec) -> Row {
    Row { name, args: Args::Files(spec), glob: true, ..BASE }
}

/// 讀取檔案內容。
const fn reads(name: &'static str, spec: Spec) -> Row {
    Row { reads: true, ..lists(name, spec) }
}

const fn own(name: &'static str, check: fn(&[ShellWord], &Scope) -> Checked) -> Row {
    Row { name, args: Args::Own(check), ..BASE }
}

const fn builtin(row: Row) -> Row {
    Row { builtin: true, ..row }
}

const fn no_glob(row: Row) -> Row {
    Row { glob: false, ..row }
}

const fn also(row: Row, check: fn(&Parsed, &Scope) -> Checked) -> Row {
    Row { check, ..row }
}

const fn flags(flags: &'static str, long: &'static [&'static str]) -> Spec {
    Spec { flags, long, ..Spec::NONE }
}

const fn values(spec: Spec, values: &'static str, long_values: &'static [&'static str]) -> Spec {
    Spec { values, long_values, ..spec }
}

const fn files(spec: Spec, files: &'static str, long_files: &'static [&'static str]) -> Spec {
    Spec { files, long_files, ..spec }
}

const fn digits(spec: Spec) -> Spec {
    Spec { digits: true, ..spec }
}

/// 第一個引數是樣式，除非以選項指定。
const fn pattern(spec: Spec) -> Spec {
    Spec { pattern: &["e", "regexp", "f", "file"], ..spec }
}

const HASH: Spec = flags("btz", &["binary", "tag", "text", "zero"]);

const LS: Spec = values(
    flags(
        "aAbBcCdfFgGhHiklLmnNopqQrRsStuUvxXZ1",
        &[
            "all", "almost-all", "author", "classify", "color", "context", "dereference", "dereference-command-line", "directory", "escape",
            "file-type", "full-time", "group-directories-first", "human-readable", "inode", "kibibytes", "literal", "no-group",
            "numeric-uid-gid", "quote-name", "recursive", "reverse", "si", "size", "zero",
        ],
    ),
    "ITw",
    &[
        "block-size", "format", "hide", "ignore", "indicator-style", "quoting-style", "sort", "tabsize", "time", "time-style", "width",
    ],
);

const GREP: Spec = files(
    values(
        flags(
            "abcEFGhHiIlLnoPqrsvwxz",
            &[
                "basic-regexp", "byte-offset", "color", "count", "extended-regexp", "files-with-matches", "files-without-match",
                "fixed-strings", "ignore-case", "invert-match", "line-number", "line-regexp", "no-filename", "no-messages", "null-data",
                "only-matching", "perl-regexp", "quiet", "recursive", "silent", "text", "with-filename", "word-regexp",
            ],
        ),
        "ABCem",
        &["after-context", "before-context", "context", "exclude", "exclude-dir", "include", "max-count", "regexp"],
    ),
    "f",
    &["file"],
);

const DIFF: Spec = files(
    values(
        flags(
            "abBcdeEfinNpqrstTuwyZ",
            &[
                "brief", "color", "context", "ed", "expand-tabs", "ignore-all-space", "ignore-blank-lines", "ignore-case",
                "ignore-space-change", "ignore-tab-expansion", "ignore-trailing-space", "initial-tab", "left-column", "minimal", "new-file",
                "no-dereference", "normal", "rcs", "recursive", "report-identical-files", "show-c-function", "side-by-side",
                "speed-large-files", "strip-trailing-cr", "suppress-blank-empty", "suppress-common-lines", "text", "unified",
            ],
        ),
        "CFILUWx",
        &["exclude", "ignore-matching-lines", "label", "show-function-line", "tabsize", "width"],
    ),
    "X",
    &["exclude-from"],
);

const DU: Spec = files(
    values(
        flags(
            "0abcDhHklmPsSx",
            &[
                "all", "apparent-size", "bytes", "count-links", "dereference-args", "human-readable", "inodes", "no-dereference", "null",
                "one-file-system", "separate-dirs", "si", "summarize", "time", "total",
            ],
        ),
        "Bdt",
        &["block-size", "exclude", "max-depth", "threshold", "time-style"],
    ),
    "X",
    &["exclude-from"],
);

const TAIL: Spec = digits(values(
    flags("fFqvz", &["follow", "quiet", "retry", "silent", "verbose", "zero-terminated"]),
    "cns",
    &["bytes", "lines", "max-unchanged-stats", "pid", "sleep-interval"],
));

#[rustfmt::skip]
pub(super) const COMMANDS: &[Row] = &[
    builtin(own("[", special::bracket)),
    no_glob(reads("base64", flags("d", &["decode"]))),
    free("basename"),
    reads("cat", flags("AbeEnstTuv", &["number", "number-nonblank", "show-all", "show-ends", "show-nonprinting", "show-tabs", "squeeze-blank"])),
    reads("cmp", values(flags("bls", &["print-bytes", "quiet", "silent", "verbose"]), "in", &["bytes", "ignore-initial"])),
    reads("comm", values(flags("123z", &["check-order", "nocheck-order", "total", "zero-terminated"]), "", &["output-delimiter"])),
    reads("cut", values(flags("nsz", &["complement", "only-delimited", "zero-terminated"]), "bcdf", &["bytes", "characters", "delimiter", "fields", "output-delimiter"])),
    own("date", special::date),
    no_glob(lists("df", values(flags("ahHiklPT", &["all", "human-readable", "inodes", "local", "no-sync", "output", "portability", "print-type", "si", "total"]), "Btx", &["block-size", "exclude-type", "type"]))),
    also(reads("diff", digits(DIFF)), special::diff),
    free("dirname"),
    lists("du", DU),
    builtin(free("echo")),
    builtin(free("false")),
    no_glob(reads("file", flags("bi", &["mime-type"]))),
    own("find", special::find),
    reads("fold", digits(values(flags("bcs", &["bytes", "characters", "spaces"]), "w", &["width"]))),
    free("free"),
    own("git", git::check),
    Row { args: Args::Search(Spec { wild_values: &["exclude", "exclude-dir", "include"], ..pattern(GREP) }), env: &["GREP_OPTIONS"], ..reads("grep", GREP) },
    reads("head", digits(values(flags("qvz", &["quiet", "silent", "verbose", "zero-terminated"]), "cn", &["bytes", "lines"]))),
    reads("hexdump", files(values(flags("bcCdovx", &["canonical", "no-squeezing", "one-byte-char", "one-byte-octal", "two-bytes-decimal", "two-bytes-hex", "two-bytes-octal"]), "ens", &["format", "length", "skip"]), "f", &["format-file"])),
    own("hostname", special::no_args),
    free("id"),
    Row { reads: true, ..own("jq", special::jq) },
    also(lists("ls", LS), special::ls),
    reads("md5sum", HASH),
    reads("nl", values(flags("p", &["no-renumber"]), "bdfhilnsvw", &["body-numbering", "footer-numbering", "header-numbering", "line-increment", "number-format", "number-separator", "number-width", "starting-line-number"])),
    own("node", special::version),
    free("nproc"),
    reads("od", Spec { attached: "w", ..values(flags("abcdfilosxv", &["output-duplicates", "width"]), "AjNSt", &["address-radix", "endian", "format", "read-bytes", "skip-bytes"]) }),
    reads("paste", values(flags("sz", &["serial", "zero-terminated"]), "d", &["delimiters"])),
    builtin(free("printf")),
    Row { env: &["CMD_ENV", "I_WANT_A_BROKEN_PS", "PS_FORMAT", "PS_PERSONALITY", "UNIX95"], ..own("ps", ps::check) },
    builtin(free("pwd")),
    own("python3", special::version),
    lists("readlink", flags("efmnqsvz", &["canonicalize", "canonicalize-existing", "canonicalize-missing", "no-newline", "quiet", "silent", "verbose", "zero"])),
    lists("realpath", files(flags("eELmPqsz", &["canonicalize", "canonicalize-existing", "canonicalize-missing", "logical", "no-symlinks", "physical", "quiet", "strip", "zero"]), "", &["relative-base", "relative-to"])),
    reads("rev", flags("0", &["zero"])),
    Row { args: Args::Search(pattern(values(flags("cFilnoSvw", &["hidden"]), "ABCgt", &[]))), env: &["RIPGREP_CONFIG_PATH"], ..no_glob(reads("rg", Spec::NONE)) },
    own("sed", special::sed),
    free("seq"),
    reads("sha1sum", HASH),
    reads("sha256sum", HASH),
    free("sleep"),
    no_glob(reads("sort", flags("bfhnruV", &[]))),
    lists("stat", values(flags("fLt", &["dereference", "file-system", "terse"]), "c", &["cached", "format", "printf"])),
    reads("strings", digits(values(flags("adfow", &["all", "data", "include-all-whitespace", "print-file-name"]), "enstTU", &["bytes", "encoding", "output-separator", "radix", "target", "unicode"]))),
    reads("tac", values(flags("br", &["before", "regex"]), "s", &["separator"])),
    reads("tail", TAIL),
    builtin(own("test", special::test)),
    free("tr"),
    builtin(free("true")),
    builtin(free("type")),
    free("uname"),
    also(no_glob(reads("uniq", flags("cdiu", &[]))), special::no_operands),
    no_glob(lists("uptime", flags("prsV", &["pretty", "raw", "since"]))),
    reads("wc", values(flags("clLmw", &["bytes", "chars", "lines", "max-line-length", "words"]), "", &["total"])),
    no_glob(lists("which", flags("a", &[]))),
    free("whoami"),
];

pub(super) fn find(name: &str, macos: bool) -> Option<&'static Row> {
    if macos { macos::find(name) } else { COMMANDS.iter().find(|row| row.name == name) }
}
