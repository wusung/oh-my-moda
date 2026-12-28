use super::*;
use std::io::{Read, Seek, SeekFrom};

const SMALL: Limits = Limits { memory: 8, stored: 20, total: 1 << 30 };

fn shared_with(memory: Limits) -> Arc<Shared> {
    Shared::new(0, "test-task".to_string(), memory, u64::MAX)
}

fn read_file(file: &SharedFile) -> String {
    let mut f = file.lock().unwrap();
    f.seek(SeekFrom::Start(0)).unwrap();
    let mut out = String::new();
    f.read_to_string(&mut out).unwrap();
    out
}

fn new_file() -> SharedFile {
    Arc::new(Mutex::new(tempfile::tempfile().unwrap()))
}

/// 切換前的 stdout、stderr，切換後的新輸出：順序為「舊 stdout、舊 stderr、新輸出」。
#[test]
fn switch_keeps_order_old_stdout_old_stderr_then_new() {
    let shared = shared_with(Limits::default());
    let out = slot(Sink::default());
    let err = slot(Sink::default());
    write_chunk(&out, b"OUT1", 4, &shared);
    write_chunk(&err, b"ERR1", 4, &shared);
    let file = new_file();
    switch_both(&out, &err, &file, &shared).unwrap();
    write_chunk(&out, b"OUT2", 8, &shared);
    write_chunk(&err, b"ERR2", 12, &shared);
    assert_eq!(read_file(&file), "OUT1ERR1OUT2ERR2");
}

/// 超過 `stored` 的差額以一行 `[N bytes omitted]` 標示，不無聲遺失。
#[test]
fn omitted_bytes_are_marked() {
    let shared = shared_with(SMALL);
    let out = slot(Sink::default());
    let err = slot(Sink::default());
    for i in 0..10u64 {
        write_chunk(&out, &[b'a'; 10], (i + 1) * 10, &shared);
    }
    let file = new_file();
    switch_both(&out, &err, &file, &shared).unwrap();
    let text = read_file(&file);
    let idx = text.rfind('[').expect("應有省略標示");
    let marker = &text[idx..];
    assert!(marker.ends_with(" bytes omitted]\n"), "{text:?}");
    let omitted: u64 = marker.trim_start_matches('[').trim_end_matches("\n").trim_end_matches(" bytes omitted]").parse().unwrap();
    // 保留內容（全為 'a'）+ 省略量 = 總寫入量 100；標示前有一個換行（自成一行）。
    assert_eq!(&text[idx - 1..idx], "\n", "{text:?}");
    assert_eq!((idx as u64 - 1) + omitted, 100, "{text:?}");
}

/// 先 EOF 的 handle 放在後面（`join` 由後往前等）：逾時取消後再 `join`，不 panic 且能結束。
#[tokio::test]
async fn join_after_cancellation_does_not_repoll_finished_handles() {
    let (open_r, open_w) = tokio::io::duplex(64);
    let shared = shared_with(Limits::default());
    let open = pump(open_r, slot(Sink::default()), Arc::clone(&shared));
    let eof = pump(std::io::Cursor::new(Vec::new()), slot(Sink::default()), shared);
    let mut readers = Readers::new(vec![open, eof]);
    assert!(tokio::time::timeout(std::time::Duration::from_millis(100), readers.join()).await.is_err());
    drop(open_w); // 關閉另一個管線 → EOF
    readers.join().await;
    assert!(readers.0.is_empty());
}

/// 已超過門檻（failed 已設定）時不移入，兩個串流都留在記憶體，回傳錯誤。
#[test]
fn failed_blocks_switch_and_keeps_memory() {
    let shared = shared_with(Limits::default());
    let out = slot(Sink::default());
    let err = slot(Sink::default());
    write_chunk(&out, b"x", 1, &shared);
    shared.set_failed("boom".to_string());
    let file = new_file();
    assert!(switch_both(&out, &err, &file, &shared).is_err());
    assert!(matches!(*lock(&out), Sink::Memory(_)));
    assert!(matches!(*lock(&err), Sink::Memory(_)));
    assert_eq!(read_file(&file), "");
}

/// 守衛被 drop（例：前景 future 被取消）時，讀取 task 被 abort。
#[tokio::test]
async fn dropping_readers_aborts_reader_tasks() {
    let (pipe, _keep_open) = tokio::io::duplex(64);
    let shared = shared_with(Limits::default());
    let handle = pump(pipe, slot(Sink::default()), shared);
    let abort = handle.abort_handle();
    drop(Readers::new(vec![handle]));
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert!(abort.is_finished());
}

/// 兩個串流共用總量：合計超過 `total` 即失敗並記錄訊息。
#[tokio::test]
async fn total_limit_is_shared_by_both_streams() {
    let shared = shared_with(Limits { total: 10, ..SMALL });
    let one = pump(std::io::Cursor::new(b"123456".to_vec()), slot(Sink::default()), Arc::clone(&shared));
    let two = pump(std::io::Cursor::new(b"12345".to_vec()), slot(Sink::default()), Arc::clone(&shared));
    let _ = one.await;
    let _ = two.await;
    let msg = shared.failure().expect("應該失敗");
    assert!(msg.contains("exceeded 10 bytes"), "{msg}");
}
