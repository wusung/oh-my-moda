//! REQ-285 type-ahead 讀鍵執行緒（Lead 裁決 2）。
//!
//! 進入 raw 後由單一執行緒持續讀 stdin、解碼成事件放進佇列；模型輸出期間的按鍵
//! 只入佇列、不回顯，下一個提示出現時由行編輯器取出並畫進輸入列（FR-285-04）。
//! 同一次 `read` 解出的事件同屬一個 batch，行編輯器以此辨識「一次貼上爆發」
//! （REQ-201 AC-201-05）。
//!
//! Ctrl-C 在行編輯器沒有讀取、且有進行中的回合（[`arm_interrupt`]）時不入佇列，
//! 記為該回合的中斷鍵（FR-285-06），由 `turn_interrupt` 輪詢 [`take_interrupt`]；
//! 兩者皆無時丟棄。回合中的單獨 Esc 同樣記為中斷鍵（REQ-109 AC-109-01：raw 會話
//! 期間 stdin 由本執行緒獨佔，SA-118 的 Esc 監看器不啟動）。

use super::decode::{Decoder, Input};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// 佇列中的一個事件。
#[derive(Debug)]
pub struct Item {
    /// 同一次讀取（或同一行預先輸入）共用的編號。
    pub batch: u64,
    /// 進入 raw 前已由核心回顯過（預先輸入），行編輯器不再回顯。
    pub echoed: bool,
    /// 讀到的時間（Ctrl-D 800 ms 判斷用）。
    pub at: Instant,
    pub input: Input,
}

#[derive(Default)]
struct State {
    items: VecDeque<Item>,
    eof: bool,
    reading: bool,
    paused: bool,
    /// 有進行中的回合（按鍵可中斷）。
    armed: bool,
    /// 回合中按下的中斷鍵（尚未被 `take_interrupt` 取走）。
    fired: Option<TurnKey>,
}

/// 中斷進行中回合的按鍵。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnKey {
    CtrlC,
    Esc,
}

struct Shared {
    state: Mutex<State>,
    cv: Condvar,
}

static SHARED: OnceLock<Shared> = OnceLock::new();
static STARTED: AtomicBool = AtomicBool::new(false);

fn shared() -> &'static Shared {
    SHARED.get_or_init(|| Shared { state: Mutex::new(State::default()), cv: Condvar::new() })
}

fn lock() -> std::sync::MutexGuard<'static, State> {
    shared().state.lock().unwrap_or_else(|e| e.into_inner())
}

/// 讀鍵執行緒是否已啟動。
pub fn started() -> bool {
    STARTED.load(Ordering::SeqCst)
}

/// 啟動讀鍵執行緒（只啟動一次）。`pre_echoed` 是進入 raw 前已在核心緩衝、
/// 已被核心回顯的位元組：逐行各自一個 batch，標記為已回顯。
pub fn start(pre_echoed: &[u8]) {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let mut batch = 0u64;
    {
        let mut st = lock();
        let mut dec = Decoder::new();
        for line in pre_echoed.split_inclusive(|&b| b == b'\n') {
            batch += 1;
            let now = Instant::now();
            for input in dec.feed(line) {
                st.items.push_back(Item { batch, echoed: true, at: now, input });
            }
        }
    }
    std::thread::Builder::new()
        .name("ommd-line-reader".into())
        .spawn(move || read_loop(batch))
        .expect("spawn line reader thread");
}

fn is_ctrl_c(input: &Input) -> bool {
    matches!(input, Input::Key(KeyEvent { code: KeyCode::Char('c'), modifiers, .. }) if modifiers.contains(KeyModifiers::CONTROL))
}

fn is_esc(input: &Input) -> bool {
    matches!(input, Input::Key(KeyEvent { code: KeyCode::Esc, .. }))
}

fn push(batch: u64, inputs: Vec<Input>) {
    if inputs.is_empty() {
        return;
    }
    let at = Instant::now();
    let mut st = lock();
    for input in inputs {
        if !st.reading && is_ctrl_c(&input) {
            fire(&mut st, TurnKey::CtrlC);
            continue;
        }
        if !st.reading && st.armed && is_esc(&input) {
            fire(&mut st, TurnKey::Esc);
            continue;
        }
        st.items.push_back(Item { batch, echoed: false, at, input });
    }
    drop(st);
    shared().cv.notify_all();
}

fn set_eof() {
    lock().eof = true;
    shared().cv.notify_all();
}

/// 等 stdin 可讀；回傳 Some(true)＝可讀、Some(false)＝逾時、None＝EOF／掛斷。
fn wait_readable(timeout_ms: i32) -> Option<bool> {
    let mut pfd = libc::pollfd { fd: libc::STDIN_FILENO, events: libc::POLLIN, revents: 0 };
    // SAFETY: 單一 pollfd。
    let r = unsafe { libc::poll(&mut pfd, 1, timeout_ms) };
    if r < 0 {
        return (std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted).then_some(false);
    }
    if r == 0 {
        return Some(false);
    }
    if pfd.revents & libc::POLLIN != 0 {
        return Some(true);
    }
    None
}

fn read_loop(mut batch: u64) {
    let mut dec = Decoder::new();
    let mut buf = [0u8; 4096];
    loop {
        if lock().paused {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        // 有未解完的序列（單獨 ESC、不完整 UTF-8）時短逾時後 flush。
        let timeout = if dec.pending() { 30 } else { 100 };
        match wait_readable(timeout) {
            None => break,
            Some(false) => {
                if dec.pending() {
                    batch += 1;
                    push(batch, dec.flush());
                }
                continue;
            }
            Some(true) => {}
        }
        // SAFETY: 讀入本地緩衝。
        let n = unsafe { libc::read(libc::STDIN_FILENO, buf.as_mut_ptr() as *mut _, buf.len()) };
        if n == 0 {
            break;
        }
        if n < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            break;
        }
        batch += 1;
        push(batch, dec.feed(&buf[..n as usize]));
    }
    set_eof();
}

/// 行編輯器開始／結束讀取（影響 Ctrl-C 的去向）。
pub fn set_reading(on: bool) {
    lock().reading = on;
}

/// 取下一個事件（阻塞）；EOF 且佇列已空回 `None`。
pub fn next() -> Option<Item> {
    let sh = shared();
    let mut st = lock();
    loop {
        if let Some(item) = st.items.pop_front() {
            return Some(item);
        }
        if st.eof {
            return None;
        }
        st = sh.cv.wait(st).unwrap_or_else(|e| e.into_inner());
    }
}

/// 佇列下一個事件是否與 `batch` 同一次讀取（貼上爆發仍在繼續）。
pub fn continues_batch(batch: u64) -> bool {
    lock().items.front().map(|i| i.batch == batch).unwrap_or(false)
}

fn fire(st: &mut State, key: TurnKey) {
    if st.armed {
        st.armed = false;
        st.fired = Some(key);
    }
}

/// 回合開始：之後的 Ctrl-C／Esc 記為中斷鍵。讀鍵執行緒未啟動回 false。
pub fn arm_interrupt() -> bool {
    if !started() {
        return false;
    }
    let mut st = lock();
    st.armed = true;
    st.fired = None;
    true
}

/// 取出回合中按下的中斷鍵。
pub fn take_interrupt() -> Option<TurnKey> {
    lock().fired.take()
}

/// 回合結束：撤銷中斷登記。
pub fn disarm_interrupt() {
    let mut st = lock();
    st.armed = false;
    st.fired = None;
}

/// 觸發進行中回合的中斷（行編輯器在回合中的確認提示收到 Ctrl-C 時用）。
pub fn fire_interrupt() {
    fire(&mut lock(), TurnKey::CtrlC);
}

/// 暫停／恢復讀鍵（外部互動程式執行期間把終端交出去）。
pub fn set_paused(on: bool) {
    lock().paused = on;
}
