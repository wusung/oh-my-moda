use super::*;

fn line() -> Line {
    Line { drawn: false, resume_at: None }
}

#[test]
fn erases_only_what_was_drawn() {
    let (mut line, mut out) = (line(), Vec::new());
    line.erase(&mut out);
    assert!(out.is_empty(), "沒有動畫時不得清除目前這一行");

    line.draw(&mut out, Instant::now(), "| Bash (0s)");
    assert_eq!(out, b"\r\x1b[2K| Bash (0s)");
    out.clear();
    line.erase(&mut out);
    line.erase(&mut out);
    assert_eq!(out, ERASE, "只清一次");
}

#[test]
fn resumes_after_the_delay() {
    let (mut line, mut out, now) = (line(), Vec::new(), Instant::now());
    line.resume_at = Some(now + RESUME_DELAY);
    line.draw(&mut out, now, "x");
    assert!(out.is_empty());
    line.erase(&mut out);
    assert!(out.is_empty(), "沒畫出就不清除");
    line.draw(&mut out, now + RESUME_DELAY, "x");
    assert_eq!(out, b"\r\x1b[2Kx");
}

/// 其他執行緒持有鎖時仍會輸出，不會一直等待。
#[test]
fn prints_even_when_the_line_is_held() {
    let held = lock();
    let printed = std::thread::spawn(|| {
        let mut printed = 0;
        print_above(|| printed += 1);
        printed
    });
    assert_eq!(printed.join().unwrap(), 1);
    drop(held);
}
