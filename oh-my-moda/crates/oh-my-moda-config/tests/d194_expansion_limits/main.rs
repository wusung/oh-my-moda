//! D-194：展開後會變長的命令，判定時的記憶體與時間都有上限。只呼叫判定函式，不執行任何命令。
//!
//! 本檔使用計量配置器：超過 [`HARD_LIMIT`] 時配置失敗，測試行程立即中止，不會拖累整台機器。
#![cfg(unix)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use oh_my_moda_config::bash_script::ShellKind;
use oh_my_moda_config::permission::bash_files::files;
use oh_my_moda_config::permission::protected::{check, Hit, Session};

const HARD_LIMIT: usize = 1 << 30;
/// 一次判定最多可以使用的記憶體。
const PEAK_LIMIT: usize = 256 << 20;

struct Metered;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
/// 計量是整個行程共用的，一次只量一個命令。
static ONE: Mutex<()> = Mutex::new(());

// SAFETY: 配置與釋放都交給 `System`，這裡只計數；超過上限時依約定回傳空指標。
unsafe impl GlobalAlloc for Metered {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let live = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
        if live > HARD_LIMIT {
            LIVE.fetch_sub(layout.size(), Relaxed);
            return std::ptr::null_mut();
        }
        PEAK.fetch_max(live, Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static METERED: Metered = Metered;

/// 目前執行緒使用的 CPU 時間；機器忙碌時不受影響。
fn cpu_time() -> Duration {
    let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `now` 是有效的可寫位置。
    assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut now) }, 0);
    Duration::new(now.tv_sec as u64, now.tv_nsec as u32)
}

struct Cost {
    peak: usize,
    time: Duration,
}

fn measure<T>(run: impl FnOnce() -> T) -> (T, Cost) {
    let before = LIVE.load(Relaxed);
    PEAK.store(before, Relaxed);
    let start = cpu_time();
    let out = run();
    (out, Cost { peak: PEAK.load(Relaxed).saturating_sub(before), time: cpu_time() - start })
}

/// 最多量 10 次，保留時間最短的一次；任何一次在上限以內就停。
/// 某次超過上限的 10 倍時立即停止，避免真正退化時跑太久。
/// 記憶體峰值取各次量測的最大值，不可因為重複量測而變寬。
fn fastest<T>(limit: Duration, run: impl Fn() -> T) -> (T, Cost) {
    let mut best = measure(&run);
    if best.1.time >= limit * 10 {
        return best;
    }
    for _ in 1..10 {
        if best.1.time <= limit {
            break;
        }
        let next = measure(&run);
        if next.1.time >= limit * 10 {
            return next;
        }
        let peak = best.1.peak.max(next.1.peak);
        if next.1.time < best.1.time {
            best = next;
        }
        best.1.peak = peak;
    }
    best
}

const CWD: &str = "/home/nobody-d194/proj";
const HOME: &str = "/home/nobody-d194";

/// 兩個走訪同一份命令的判定都量：刪除與受保護路徑，以及 `Read`、`Edit` 規則用的檔案清單。
fn judge(name: &str, command: &str, limit: Duration) -> Option<Hit> {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let args = serde_json::json!({ "command": command });
    let session = Session::default();
    let (hit, first) = fastest(limit, || check("bash", &args, Path::new(CWD), Some(Path::new(HOME)), &session));
    let (_, second) = fastest(limit, || files(ShellKind::Sh, command, Path::new(CWD), Some(Path::new(HOME))));
    for (what, cost) in [("check", first), ("files", second)] {
        eprintln!("{name:<28} {what} {:>4} MB {:>5} ms", cost.peak >> 20, cost.time.as_millis());
        assert!(cost.peak <= PEAK_LIMIT, "{name} {what}：{} MB；{command:.200}", cost.peak >> 20);
        assert!(cost.time <= limit, "{name} {what}：{:?}；{command:.200}", cost.time);
    }
    hit
}

const SECOND: Duration = Duration::from_secs(1);

fn critical(name: &str, command: &str) {
    let hit = judge(name, command, SECOND);
    let Some(Hit::CriticalRemoval(shown)) = hit else { panic!("{name}：應為關鍵路徑：{command:.200}") };
    assert!(shown.as_os_str().len() < 1000, "{name}：訊息含有展開後的內容");
}

fn not_critical(name: &str, command: &str) {
    let hit = judge(name, command, SECOND);
    assert!(!matches!(hit, Some(Hit::CriticalRemoval(_))), "{name}：不應為關鍵路徑：{command:.200}");
}

/// `script` 以 `$1` 再執行自己；`more` 是其餘引數，`rest` 是第一層的引數。
fn recursive(zero: &str, more: &str, tail: &str, rest: &str) -> String {
    let script = format!("sh -c \"$1\" {zero} \"$1\" {more}{tail}");
    format!("sh -c '{script}' xxxx '{script}' {rest}")
}

/// 每進一層就加倍。
#[test]
fn contents_that_double_in_every_layer() {
    for (name, zero, more) in [("$2$2", "_", "\"$2$2\""), ("$@$@", "_", "\"$@$@\""), ("$*$*", "_", "\"$*$*\""), ("$0$0", "\"$0$0\"", "")] {
        not_critical(name, &recursive(zero, more, "", "xxxx"));
        // 刪除命令只出現在引數裡：超過上限而沒有走訪時從嚴
        critical(name, &recursive(zero, more, " \"rm -rf ~\"", "xxxx"));
    }
    for set in ["x=\"$x$x\" sh", "export x=\"$x$x\"; sh", "env x=\"$x$x\" sh", "y=$x; export x=$y$y; sh"] {
        let script = format!("{set} -c \"$1\" _ \"$1\"");
        not_critical(set, &format!("export x=xxxx; sh -c '{script}' _ '{script}'"));
        critical(set, &format!("export x=xxxx; sh -c '{script}; rm -rf \"$x\"/*' _ '{script}; rm -rf \"$x\"/*'"));
    }
}

/// 只有一層，但同一段長文字用了很多次。
#[test]
fn long_values_used_many_times() {
    let long = "x".repeat(20_000);
    for (name, uses, setup) in [("$x", "$x", format!("x={long}; ")), ("$1", "$1", format!("set -- {long}; ")), ("$@", "$@", format!("set -- {long} {long}; "))] {
        let many = uses.repeat(20_000);
        critical(name, &format!("{setup}rm -rf \"{many}\""));
        critical(name, &format!("{setup}rm -rf {many}"));
        critical(name, &format!("{setup}sh -c \"rm -rf {many}\""));
        critical(name, &format!("{setup}sh -c '\"$1\"' _ \"rm -rf {many}\""));
        judge(name, &format!("{setup}cat \"{many}\"; sh -c \"echo {many}\""), SECOND);
    }
    let parts = "a/".repeat(10_000);
    judge("many components", &format!("x={parts}; rm -rf \"$x$x$x$x$x$x\""), SECOND);
    judge("many removals", &format!("x={}; {}", "a/".repeat(1_000), "rm -rf \"$x\"; ".repeat(5_000)), SECOND);
    judge("printed directory", &format!("x=$(pwd); rm -rf \"{}\"", "$x".repeat(50_000)), SECOND);
}

/// 可能的內容互相組合。
#[test]
fn combinations_of_arguments() {
    let long = "x".repeat(200);
    let args = vec![long.as_str(); 100].join(" ");
    let many = "$@".repeat(5_000);
    critical("$@ × $@", &format!("sh -c 'rm -rf \"{many}\"' _ {args}"));
    critical("$@ × $@ script", &format!("sh -c 'sh -c \"rm -rf {many}\"' _ {args}"));
    judge("empty arguments", &format!("sh -c 'cat \"{many}\"' _ {}", "'' ".repeat(5_000)), SECOND);
    judge("set in branches", &format!("a && set -- {args}; {}", format!("a && set -- {long}; ").repeat(100)), SECOND);
}

/// 大括號展開：項目數與每一項的長度。
#[test]
fn braces_with_long_contents() {
    let long = "x".repeat(50_000);
    let pairs = "{a,b}".repeat(8);
    critical("many items", &format!("rm -rf {{{}}}{long}", ",".repeat(50_000)));
    critical("many items in a script", &format!("sh -c {{'rm -rf ~'{}}}{long}", ",".repeat(50_000)));
    critical("pairs", &format!("rm -rf {pairs}{pairs}{pairs}"));
    critical("pairs × long", &format!("rm -rf {pairs}{long}"));
    critical("script after many words", &format!("sh -c 'rm -rf ~' {}", format!("{pairs} ").repeat(2_500)));
    judge("echo", &format!("echo {}", format!("{pairs} ").repeat(2_500)), SECOND);
    judge("open braces", &format!("echo {}", "{".repeat(100_000)), SECOND);
}

/// 變數與狀態隨命令、群組與腳本複製。
#[test]
fn copies_of_the_state() {
    let long = "x".repeat(50_000);
    let names: String = (0..4_000).map(|i| format!("a{i}=x; ")).collect();
    let groups = format!("{}a{}", "( ".repeat(38), " )".repeat(38));
    judge("groups", &format!("x={long}; set -- {long}; {groups}"), SECOND);
    judge("many groups", &format!("x={long}; set -- {long}; {}", "(a); ".repeat(2_000)), SECOND);
    judge("find -exec × names", &format!("{names} find . {}", "-exec sh -c x \\; ".repeat(2_500)), SECOND);
    judge("find -exec × value", &format!("A={long} find . {}", "-exec sh -c x \\; ".repeat(2_500)), SECOND);
    judge("find {} × starts", &format!("find {} {}", "a ".repeat(5_000), "-exec sh -c x {} \\; ".repeat(2_000)), SECOND);
    judge("find {} × names", &format!("find {} {} {}", "abc/".repeat(2_000), "-name '*a*b*c*d' ".repeat(500), "-exec sh -c x {} \\; ".repeat(1_000)), SECOND);
    judge("find -execdir × starts", &format!("find {} {}", "a ".repeat(5_000), "-execdir sh -c x \\; ".repeat(2_000)), SECOND);
    let start = format!("/{}", "a".repeat(15_000));
    for command in ["echo", "sh -c x", "rm -rf"] {
        judge("many {} in a word", &format!("find {start} -exec {command} {} \\;", "{}".repeat(8_000)), SECOND);
        judge("many {} in quotes", &format!("find {start} -exec {command} '{}' \\;", "{} ".repeat(8_000)), SECOND);
    }
    judge("long directory", &format!("cd {}; find . {}", "a/".repeat(2_000), "-exec sh -c x \\; ".repeat(2_500)), SECOND);
}

/// 執行其他命令的指令層層相接。
#[test]
fn chains_of_carriers() {
    for carrier in ["xargs ", "find . -exec ", "env ", "xargs env "] {
        critical(carrier, &format!("{}sh -c 'rm -rf ~'", carrier.repeat(30)));
        critical(carrier, &format!("{}sh -c 'rm -rf ~'", carrier.repeat(50_000 / carrier.len())));
        judge(carrier, &format!("{}sh -c x", carrier.repeat(50_000 / carrier.len())), SECOND);
    }
}

/// 固定種子的亂數；失敗時訊息中有完整的命令可以重現。
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn pick(&mut self, from: &[&'static str]) -> &'static str {
        from[self.below(from.len())]
    }

    /// 由變數與位置參數組成的字詞。
    fn word(&mut self) -> String {
        const PARTS: [&str; 16] = ["$0", "$1", "$2", "$@", "$*", "$x", "$y", "${1}", "${x:-a}", "$HOME", "$PWD", "$(pwd)", "a", "/", "{a,b}", " "];
        let part = self.pick(&PARTS);
        let times = [1, 2, 2, 3, 40, 2_000][self.below(6)];
        let text: String = if self.below(3) == 0 { part.repeat(times) } else { (0..times.min(6)).map(|_| self.pick(&PARTS)).collect() };
        if self.below(4) == 0 { text.replace(' ', "") } else { format!("\"{text}\"") }
    }

    fn words(&mut self, most: usize) -> String {
        (0..self.below(most + 1)).map(|_| self.word() + " ").collect()
    }

    fn script(&mut self, depth: usize) -> String {
        let count = 1 + self.below(4);
        (0..count).map(|_| self.command(depth) + self.pick(&["; ", " && ", " | ", " & ", "\n"])).collect::<String>() + "a"
    }

    fn command(&mut self, depth: usize) -> String {
        let shell = self.pick(&["sh", "bash", "x=\"$x$x\" sh", "env y=$x$x bash", "find . -exec sh", "xargs sh"]);
        match self.below(if depth == 0 { 9 } else { 14 }) {
            0 => format!("rm -rf {}", self.words(3)),
            1 => format!("cat {}> {}", self.words(3), self.word()),
            2 => format!("set -- {}{}", self.words(4), "b".repeat(self.below(3_000))),
            3 => format!("x={}", self.word()),
            4 => format!("export {}={}", self.pick(&["x", "y"]), "c".repeat(1 + self.below(3_000))),
            5 => self.pick(&["shift", "cd sub", "cd ..", "HOME=/", "unset x", "a || set -- p q"]).to_string(),
            // 腳本來自引數：每一層都會再執行自己
            6 | 7 => format!("{shell} -c \"$1\" {} \"$1\" {}", self.word(), self.words(3)),
            8 => format!("{shell} -c \"{}\" {}", self.pick(&["$1", "$@", "rm -rf $1", "sh -c '$1' $@"]), self.words(3)),
            9 | 10 => format!("( {} )", self.script(depth - 1)),
            _ => {
                let script = self.script(depth - 1).replace('\'', "'\\''");
                format!("{shell} -c '{script}' {} '{script}' {}", self.word(), self.words(3))
            }
        }
    }
}

/// 隨機組合位置參數、變數與巢狀的 `sh -c`；最多使用 10 秒的 CPU 時間。
#[test]
fn random_combinations_stay_within_limits() {
    let mut random = Random(0x0D19_4D19_4D19_4D19);
    // 其他測試佔用計量時的等待不算
    let start = cpu_time();
    let mut count = 0;
    while count < 300 && cpu_time() - start < Duration::from_secs(10) {
        let command = random.script(3);
        judge(&format!("random {count}"), &command, SECOND);
        count += 1;
    }
    eprintln!("random: {count} commands in {:?}", cpu_time() - start);
    assert!(count >= 20, "只判定了 {count} 個");
}
