//! 帶範圍的 allow 規則（FR-153-28～32）：白名單，看不懂的一律不放行。

use std::path::{Component, Path};

use super::evaluated::{deferred, has_substitution, is_plain_test, is_test, operands, reevaluates};
use super::external::is_external;
use super::prefix::allow_positions;
use super::segment::{assignment, base_name, is_complete, join, text_from};
use super::targets::{approve_read, approve_tee, find_action, is_file_command, may_add_links};
use super::writes::{approve, edit_rules, Place};
use super::{short, Pattern};
use crate::bash_script::{Heading, Item, Op, Reading, Redirect, ShellKind, ShellWord, Simple, Token};
use crate::permission::readonly::{self, builtins};
use crate::permission::scope::within_working_directories;
use crate::settings::PermissionMode;

/// 帶範圍的規則不放行更長的命令。
const MAX_CHARS: usize = 10_000;

/// 不論有沒有規則都不放行：會執行引數中的命令，或取代目前的 shell（FR-153-34）。
const NEVER: [&str; 7] = ["eval", "exec", "flock", "ionice", "setsid", "trap", "watch"];

/// 命令可以放行時回傳其中一條規則，否則回傳原因。
pub(super) fn permits<'r>(
    command: &str,
    shell: ShellKind,
    readings: &[Reading],
    patterns: &[Pattern<'r>],
    place: Option<&Place>,
) -> Result<&'r str, String> {
    let asked = place;
    let edits = place.map(|p| edit_rules(p.permissions));
    let place = place.zip(edits.as_ref()).map(|(p, permissions)| Place { permissions, ..*p });
    let place = place.as_ref();
    if readings.iter().any(|r| r.parsed.is_err()) {
        return Err("無法解析這個命令，allow 規則不放行".to_string());
    }
    let same = |text: &str| !text.contains('*') && (text == command || text == command.trim());
    if let Some(exact) = patterns.iter().find(|p| p.text.as_deref().is_some_and(same)) {
        for reading in readings {
            let mut all = Vec::new();
            commands(&reading.items, &mut all);
            let moved = all.iter().any(|cmd| changes_directory(cmd));
            all.iter().flat_map(|cmd| &cmd.writes).try_for_each(|w| approve(w, moved, place))?;
        }
        return Ok(exact.rule);
    }
    if command.chars().count() > MAX_CHARS {
        return Err(format!("命令超過 {MAX_CHARS} 個字元，只有不帶範圍的 allow 規則才放行"));
    }
    if command.contains("$\\\n") || command.contains('\0') {
        return Err("命令在 `$` 之後換行，allow 規則不放行".to_string());
    }
    let mut walker = Walker { shell, patterns, place, asked, moved: false, simple: false, changed: false, linked: false, edited: false, rule: None };
    for reading in readings {
        if !is_complete(&reading.items) {
            return Err("命令的語法不完整，allow 規則不放行".to_string());
        }
        // 迴圈中後面的 `cd` 也會影響前面的寫入
        walker.moved = reading.items.contains(&Item::Open) && reading.items.iter().any(|i| matches!(i, Item::Command(c) if changes_directory(c)));
        walker.simple = reading.items.iter().all(|i| matches!(i, Item::Command(_) | Item::Op(Op::Seq | Op::And | Op::Or | Op::Pipe)));
        // 迴圈、管線與背景執行時，寫在後面的 `mv`、`ln` 也可能先執行
        walker.linked = links_early(&reading.items);
        walker.changed = walker.linked;
        walker.run(&reading.items)?;
    }
    // acceptEdits 的檔案命令不需要規則
    walker.rule.or(walker.edited.then_some(ACCEPT_EDITS)).ok_or_else(|| no_rule(command))
}

/// 全部由 acceptEdits 放行、沒有用到規則時，判定結果顯示的名稱。
const ACCEPT_EDITS: &str = "acceptEdits";

fn no_rule(segment: &str) -> String {
    format!("沒有 allow 規則符合「{}」", short(segment))
}

/// 所有簡單命令，含子 shell 與替換內的。
fn commands<'a>(items: &'a [Item], out: &mut Vec<&'a Simple>) {
    for item in items {
        match item {
            Item::Command(cmd) => {
                cmd.subs.iter().for_each(|sub| commands(sub, out));
                out.push(cmd);
            }
            Item::Group(inner) => commands(inner, out),
            Item::Op(_) | Item::Open | Item::Brace | Item::Branch | Item::Close | Item::Coproc | Item::Function => {}
        }
    }
}

fn changes_directory(cmd: &Simple) -> bool {
    let words = &cmd.written.words;
    let last = allow_positions(words).pop().unwrap_or_default();
    let name = words[last.min(words.len())..].iter().find(|w| assignment(&w.raw).is_none());
    name.is_some_and(|w| matches!(w.plain.as_str(), "cd" | "pushd" | "popd"))
}

fn may_link(cmd: &Simple) -> bool {
    let words = &cmd.written.words;
    let last = allow_positions(words).pop().unwrap_or_default().min(words.len());
    may_add_links(&words[last..])
}

/// 是否有 `mv`、`ln` 等命令可能比寫在它前面的命令先執行。
fn links_early(items: &[Item]) -> bool {
    let commands = || items.iter().filter_map(|i| if let Item::Command(c) = i { Some(c) } else { None });
    let unordered = items.iter().any(|i| matches!(i, Item::Open | Item::Op(Op::Pipe | Op::Background)));
    unordered && commands().count() > 1 && commands().any(may_link)
}

struct Walker<'p, 'r> {
    shell: ShellKind,
    patterns: &'p [Pattern<'r>],
    place: Option<&'p Place<'p>>,
    /// 同 `place`，但保留 `Read(路徑)` 規則，供唯讀判定使用。
    asked: Option<&'p Place<'p>>,
    moved: bool,
    /// 沒有迴圈、群組與背景執行，前面靠規則放行的也都是外部程式；唯讀的段落才能不靠規則放行（FR-304-04）。
    simple: bool,
    /// 前面有靠規則放行或寫入檔案的段落，可能已改動檔案。
    changed: bool,
    /// 前面有搬移、建立連結或複製目錄的檔案命令；之後的路徑可能經由連結指到工作目錄外。
    linked: bool,
    /// 有 acceptEdits 放行的檔案命令。
    edited: bool,
    /// 第一條用到的規則。
    rule: Option<&'r str>,
}

impl Walker<'_, '_> {
    fn run(&mut self, items: &[Item]) -> Result<(), String> {
        let refuse = |what: &str| Err(format!("命令含 {what}，帶範圍的 allow 規則不放行"));
        for item in items {
            match item {
                Item::Command(cmd) => self.command(cmd)?,
                Item::Op(_) | Item::Open | Item::Branch | Item::Close => {}
                Item::Group(_) => return refuse("`( … )`"),
                Item::Brace => return refuse("`{ … }`"),
                Item::Coproc => return refuse("`coproc`"),
                Item::Function => return refuse("函式定義"),
            }
        }
        Ok(())
    }

    fn command(&mut self, cmd: &Simple) -> Result<(), String> {
        let written = &cmd.written;
        match &written.heading {
            None | Some(Heading::Condition) => {}
            Some(Heading::For(words)) => check_loop(words)?,
            Some(Heading::Select(_)) => return Err("命令含 `select`，帶範圍的 allow 規則不放行".to_string()),
            Some(Heading::Case(_)) => return Err("命令含 `case`，帶範圍的 allow 規則不放行".to_string()),
            Some(Heading::Heredoc) => return Err("命令含會展開的 here-doc，帶範圍的 allow 規則不放行；分隔字可加上引號".to_string()),
        }
        for redirect in &written.redirects {
            self.check_redirect(redirect, written.words.len())?;
            check_word(&redirect.target)?;
        }
        written.words.iter().try_for_each(check_word)?;
        // 算術式也會當成命令解析一次；其他展開已由 `check_word` 拒絕，這裡再確認一次
        let math = written.words.iter().any(|w| w.expansions.iter().any(|e| is_arithmetic(e)));
        if !cmd.subs.is_empty() && !math {
            return Err("命令含命令替換或行程替換，帶範圍的 allow 規則不放行".to_string());
        }
        let linked = self.linked; // 重新導向在命令執行之前開啟檔案
        if !written.words.is_empty() {
            self.words(cmd)?;
        }
        self.linked |= may_link(cmd);
        let place = self.place.map(|p| Place { accept_edits: p.accept_edits && !linked, ..*p });
        cmd.writes.iter().try_for_each(|w| approve(w, self.moved, place.as_ref()))?;
        cmd.reads.iter().try_for_each(|w| approve_read(w, self.moved, linked, self.asked))?;
        self.changed |= cmd.writes.iter().any(|w| w.text() != "/dev/null");
        self.moved |= changes_directory(cmd);
        Ok(())
    }

    fn check_redirect(&self, redirect: &Redirect, words: usize) -> Result<(), String> {
        let refuse = |why: &str| Err(format!("「{}」{why}，allow 規則不放行", short(&redirect.raw)));
        // `{PATH}>f` 會把變數設為檔案描述子的編號，影響後面的命令
        if redirect.fd.starts_with('{') {
            return refuse("會設定變數");
        }
        // dash 會把這些寫法拆成另一個命令或引數
        if self.shell == ShellKind::Sh && (redirect.fd.len() > 1 || (redirect.op.starts_with("&>") && redirect.at < words)) {
            return refuse("在不同的 shell 有不同的結果");
        }
        if ["/dev/tcp/", "/dev/udp/"].iter().any(|p| redirect.target.plain.starts_with(p)) {
            return refuse("在 bash 中會建立網路連線");
        }
        Ok(())
    }

    fn words(&mut self, cmd: &Simple) -> Result<(), String> {
        let words = &cmd.written.words;
        let positions = allow_positions(words);
        let last = positions.last().copied().unwrap_or_default();
        let shown = || text_from(cmd, 0);
        let Some(name) = words[last..].iter().find(|w| assignment(&w.raw).is_none()) else {
            return Err(format!("「{}」只設定變數，帶範圍的 allow 規則不放行", short(&shown())));
        };
        let plain = name.raw == name.plain && name.expansions.is_empty();
        if !plain || (name.raw.contains(['*', '?', '[']) && !matches!(name.raw.as_str(), "[" | "[[")) {
            return Err(format!("命令名稱「{}」含引號、反斜線、變數或萬用字元，allow 規則不放行", short(&name.raw)));
        }
        // `trap - EXIT` 只是還原
        let resets = name.raw == "trap" && deferred(&words[last..]).is_empty();
        if NEVER.contains(&base_name(&name.raw)) && !resets {
            return Err(format!("帶範圍的 allow 規則不放行 `{}`", base_name(&name.raw)));
        }
        if is_test(&name.raw) {
            // `[ * ]` 展開成檔名後可能含 `-v` 等運算子；`[[ … ]]` 不展開
            let globs = name.raw != "[[" && cmd.words[last.min(cmd.words.len())..].iter().skip(1).any(ShellWord::is_wild);
            // 有任何展開都要詢問（FR-320-09），包含唯讀判定接受的 `$HOME`
            let fixed = words[last..].iter().all(|w| w.expansions.is_empty());
            let harmless = fixed && ((is_plain_test(&words[last..]) && !globs) || self.is_harmless(cmd));
            if harmless && cmd.written.redirects.is_empty() {
                return Ok(());
            }
            return Err(format!("測試式「{}」含展開、萬用字元、重新導向，或會計算的運算元，allow 規則不放行", short(&shown())));
        }
        if operands(&words[last..]).iter().any(|w| has_substitution(&w.plain)) {
            return Err(format!("「{}」的引數含命令替換，bash 會執行，allow 規則不放行", short(&shown())));
        }
        // 變數的內容可能由前面的命令設定，這裡無法得知
        if reevaluates(&words[last..]) {
            return Err(format!("「{}」會把變數或引數的內容當成算式或名稱再計算一次，帶範圍的 allow 規則不放行", short(&shown())));
        }
        if !deferred(&words[last..]).is_empty() {
            return Err(format!("「{}」的引數是之後才執行的命令，帶範圍的 allow 規則不放行", short(&shown())));
        }
        check_indirect(base_name(&name.raw), &words[last..], cmd)?;
        if base_name(&name.raw) == "tee" && cmd.words.len() == words.len() {
            approve_tee(&words[last..], &cmd.words[last..], (self.moved, self.linked), self.place)?;
        }
        let action = if base_name(&name.raw) == "find" { find_action(&words[last..]) } else { None };
        let mut texts: Vec<String> = positions.iter().map(|at| join(words[*at..].iter().map(|w| w.raw.as_str()))).collect();
        if !cmd.written.redirects.is_empty() {
            texts.extend(positions.iter().map(|at| text_from(cmd, *at)));
        }
        let fits = |p: &&Pattern| action.is_none() || p.text.as_ref().is_some_and(|text| !text.contains('*'));
        if let Some(found) = self.patterns.iter().filter(fits).find(|p| texts.iter().any(|t| p.matches(t))) {
            self.rule.get_or_insert(found.rule);
            self.changed = true;
            // 其他命令可能改變 shell 狀態（PATH、別名…），之後的命令名稱不一定是原本的程式
            self.simple &= is_external(words);
            return Ok(());
        }
        if self.is_harmless(cmd) || self.is_read_only(&shown()) {
            return Ok(());
        }
        let segment = join(words.iter().map(|w| w.raw.as_str()));
        if !self.moved && !self.linked && is_file_command(&segment, self.place) {
            (self.edited, self.changed) = (true, true);
            return Ok(());
        }
        match action {
            Some(action) => Err(format!("`find` 含 `{}`，帶 `*` 的 allow 規則不放行", short(action))),
            None => Err(no_rule(&shown())),
        }
    }

    /// 無副作用的內建命令，不需要規則；判定與唯讀命令共用。
    fn is_harmless(&self, cmd: &Simple) -> bool {
        let (words, parsed) = (&cmd.written.words, &cmd.words);
        let (name, args) = (words[0].raw.as_str(), &words[1..]);
        if name == "cd" {
            return matches!(args, [to] if self.stays_inside(to));
        }
        parsed.len() == words.len() && builtins::check(name, &parsed[1..]).is_ok()
    }

    /// 這一段是唯讀的命令（D-172）。
    fn is_read_only(&self, segment: &str) -> bool {
        let Some(p) = self.asked.filter(|_| self.simple && !self.moved) else { return false };
        readonly::check(segment, p.permissions, p.cwd, self.changed, PermissionMode::Manual, || p.roots.clone()).is_ok()
    }

    /// `cd` 到工作目錄內的一般路徑。
    fn stays_inside(&self, to: &Token) -> bool {
        let path = Path::new(&to.plain);
        let plain = to.expansions.is_empty() && !to.plain.is_empty() && !to.plain.starts_with(['-', '~']) && !to.plain.contains(['*', '?', '[']);
        plain
            && !path.components().any(|c| c == Component::ParentDir)
            && (path.is_absolute() || !self.moved)
            && self.place.is_some_and(|p| within_working_directories(path, p.cwd))
    }
}

/// 改名執行，或執行看不到內容的腳本（FR-153-33）。`words` 從命令名稱開始。
fn check_indirect(name: &str, words: &[Token], cmd: &Simple) -> Result<(), String> {
    let renames = |w: &Token| w.plain.starts_with('-') && w.plain.contains('p');
    if name == "hash" && words[1..].iter().any(renames) {
        return Err("命令含 `hash -p`，之後的命令名稱不一定是原本的程式，allow 規則不放行".to_string());
    }
    if matches!(name, "." | "source") && cmd.written.redirects.iter().any(|r| r.op.starts_with("<<")) {
        return Err(format!("帶範圍的 allow 規則不放行從標準輸入執行腳本的 `{name}`"));
    }
    Ok(())
}

/// 迴圈變數不得是會影響後面命令的環境變數。
fn check_loop(words: &[Token]) -> Result<(), String> {
    let harmless = |name: &str| !name.contains("proxy") && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !words.first().is_some_and(|w| harmless(&w.raw)) {
        return Err("迴圈變數可能影響後面的命令，allow 規則不放行；請改用小寫名稱".to_string());
    }
    words.iter().try_for_each(check_word)
}

/// 字詞不得含 `$HOME`、數字運算以外的展開，也不得含大括號展開。
fn check_word(word: &Token) -> Result<(), String> {
    let known = |e: &String| e == "$HOME" || is_arithmetic(e);
    if let Some(odd) = word.expansions.iter().find(|e| !known(e)) {
        return Err(format!("命令含「{}」，帶範圍的 allow 規則不放行", short(odd)));
    }
    // 舊式算術 `$[…]`；雙引號內的不在 `expansions` 中
    if has_old_arithmetic(&word.raw) {
        return Err(format!("命令含「{}」，帶範圍的 allow 規則不放行", short(&word.raw)));
    }
    if expands_braces(&word.raw) {
        return Err(format!("命令含大括號展開「{}」，帶範圍的 allow 規則不放行", short(&word.raw)));
    }
    Ok(())
}

/// `$((…))`，內容只有數字與運算符號。
fn is_arithmetic(expansion: &str) -> bool {
    let inner = expansion.strip_prefix("$((").and_then(|e| e.strip_suffix("))"));
    inner.is_some_and(|e| e.chars().all(|c| c.is_ascii_digit() || " +-*/%()".contains(c)))
}

/// 是否有單引號以外、未跳脫的 `$[`。
fn has_old_arithmetic(raw: &str) -> bool {
    let (mut single, mut double) = (false, false);
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' if !double => single = !single,
            '"' if !single => double = !double,
            '\\' if !single => drop(chars.next()),
            '$' if !single && chars.peek() == Some(&'[') => return true,
            _ => {}
        }
    }
    false
}

/// 是否有沒加引號的 `{a,b}` 或 `{1..3}`。
fn expands_braces(raw: &str) -> bool {
    let (mut quote, mut open, mut splits) = (None, false, false);
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (None | Some('"'), '\\') => {
                chars.next();
            }
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '{') => open = true,
            (None, ',') => splits |= open,
            (None, '.') => splits |= open && chars.peek() == Some(&'.'),
            (None, '}') if splits => return true,
            (None, _) => {}
        }
    }
    false
}
