use super::*;

#[test]
fn read_only_messages() {
    for text in ["touch: cannot touch 'x': Read-only file system", "touch: 無法 touch 'x': 唯讀檔案系統", "mv: Device or resource busy"] {
        assert!(is_write_denied(text), "{text}");
    }
    assert!(!is_write_denied("Permission denied"));
}

/// D-257：`--info-fd` 內容不完整（read_pid 失敗）時，supervise 應設 refused、不放行命令。
#[test]
fn supervise_refuses_when_info_fd_incomplete() {
    let (info_reader, mut info_writer) = std::io::pipe().unwrap();
    let (gate_reader, gate_writer) = std::io::pipe().unwrap();
    // 寫入不完整的 JSON，然後關閉寫入端，讓 read_pid 讀到 UnexpectedEof
    info_writer.write_all(b"{"child-pid":").unwrap();
    drop(info_writer);
    let started = supervise(info_reader, gate_writer, &[], None);
    assert!(
        started.refused.is_some(),
        "read_pid 失敗應回報 refused，實際：{:?}",
        started.refused
    );
    assert!(
        matches!(started.process, super::Process::Gone),
        "read_pid 失敗應為 Process::Gone，不應持續等待"
    );
    drop(started);
    // gate 不應被寫入放行信號：讀取端應看到 EOF 而非 "1"
    let mut buf = [0u8; 1];
    assert_eq!(
        gate_reader.read(&mut buf).unwrap_err().kind(),
        ErrorKind::UnexpectedEof,
        "gate 不應被放行命令"
    );
}
