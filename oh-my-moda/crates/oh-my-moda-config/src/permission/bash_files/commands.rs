//! 會讀寫引數中檔案的指令清單。`cp`、`ln`、`mv`、`sed` 的引數另有規則，見上層模組。
//!
//! 新增指令：依字母序加一行。取值的選項要列出，否則它的值會被當成檔案。

use crate::permission::protected::options::Spec;

/// 選項以外的引數是什麼。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::permission) enum Operands {
    /// 都是讀取的檔案。
    Read,
    /// 都是寫入或刪除的檔案。
    Write,
    /// 第一個讀取，第二個寫入。
    Filter,
    /// 第一個是腳本或樣式，其餘是讀取的檔案；有 `given_by` 的選項時全部都是檔案。
    Script { given_by: &'static [&'static str] },
    /// 讀取；沒有引數時為目前目錄。
    List,
}

pub(in crate::permission) struct Row {
    names: &'static [&'static str],
    pub operands: Operands,
    pub spec: Spec,
    /// 值是讀取的檔案的選項。
    pub reads: &'static [&'static str],
    /// 值是寫入的檔案的選項。
    pub writes: &'static [&'static str],
}

type Names = &'static [&'static str];

const fn row(names: Names, operands: Operands, short: &'static str, long: Names) -> Row {
    Row { names, operands, spec: Spec { short, attached: "", long }, reads: &[], writes: &[] }
}

const fn reads(row: Row, reads: Names) -> Row {
    Row { reads, ..row }
}

const fn writes(row: Row, writes: Names) -> Row {
    Row { writes, ..row }
}

use Operands::{Filter, List, Read, Script, Write};

const AWK: Operands = Script { given_by: &["f", "file", "e", "source"] };
const GREP: Operands = Script { given_by: &["e", "regexp", "f", "file"] };
const GREP_LONG: Names = &[
    "after-context", "before-context", "binary-files", "context", "devices", "directories", "exclude", "exclude-dir", "exclude-from", "file",
    "include", "label", "max-count", "regexp",
];

#[rustfmt::skip]
const COMMANDS: &[Row] = &[
    reads(row(&["awk", "gawk", "mawk", "nawk"], AWK, "Fefilv", &["assign", "field-separator", "file", "include", "source"]), &["f", "file"]),
    row(&["base64"], Read, "w", &["wrap"]),
    row(&["cat"], Read, "", &[]),
    row(&["cut"], Read, "bcdf", &["bytes", "characters", "delimiter", "fields", "output-delimiter"]),
    reads(row(&["diff"], Read, "CDFILSUWXx", &["exclude", "exclude-from", "from-file", "label", "to-file", "width"]), &["from-file", "to-file"]),
    reads(row(&["egrep", "fgrep", "grep"], GREP, "ABCDdefm", GREP_LONG), &["f", "file"]),
    row(&["head"], Read, "cn", &["bytes", "lines"]),
    row(&["less"], Read, "OPTbhjkoptxyz", &[]),
    row(&["ls"], List, "ITw", &["block-size", "hide", "ignore", "tabsize", "width"]),
    row(&["mkdir"], Write, "m", &["mode"]),
    row(&["more"], Read, "n", &["lines"]),
    row(&["nl"], Read, "bdfhilnsvw", &[]),
    row(&["od"], Read, "ANSjt", &["address-radix", "format", "read-bytes", "skip-bytes"]),
    reads(row(&["rg"], GREP, "ABCEMTefgjmrt", &["file", "glob", "max-count", "regexp", "replace", "type"]), &["f", "file"]),
    row(&["rm"], Write, "", &[]),
    row(&["rmdir"], Write, "", &[]),
    writes(row(&["sort"], Read, "STkot", &["buffer-size", "field-separator", "key", "output", "parallel", "temporary-directory"]), &["o", "output"]),
    row(&["strings"], Read, "TUenst", &["bytes", "encoding", "radix"]),
    row(&["tac"], Read, "s", &["separator"]),
    row(&["tail"], Read, "cns", &["bytes", "lines", "pid", "sleep-interval"]),
    row(&["tee"], Write, "", &[]),
    row(&["touch"], Write, "drt", &["date", "reference"]),
    row(&["uniq"], Filter, "fsw", &["check-chars", "skip-chars", "skip-fields"]),
    row(&["wc"], Read, "", &["files0-from"]),
    row(&["xxd"], Filter, "cglnos", &[]),
];

/// `name` 為去掉目錄的小寫指令名稱。
pub(in crate::permission) fn find(name: &str) -> Option<&'static Row> {
    COMMANDS.iter().find(|row| row.names.contains(&name))
}
