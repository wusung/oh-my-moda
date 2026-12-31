use super::*;

const LONG: Duration = Duration::from_secs(60);

fn console(answer_within: Duration) -> (Arc<Console>, Arc<Mutex<Vec<String>>>) {
    let printed = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&printed);
    (Console::new(Box::new(move |text| log.lock().unwrap().push(text.to_string())), answer_within), printed)
}

fn last(printed: &Mutex<Vec<String>>) -> String {
    printed.lock().unwrap().last().cloned().unwrap_or_default()
}

/// 在請求等待時執行 `act`，回傳結果。
async fn during(ask: impl Future<Output = Outcome>, act: impl FnOnce()) -> Outcome {
    tokio::pin!(ask);
    assert!(futures::poll!(ask.as_mut()).is_pending(), "請求沒有等待回答");
    act();
    ask.await
}

#[tokio::test]
async fn each_request_needs_its_own_number() {
    let (console, printed) = console(LONG);
    let session = console.connect("peer");
    console.input("allow 1\n");
    let outcome = during(session.ask("Bash", "hi", "shown"), || {
        for line in ["y", "yes", "y 2", "y 1 now", "allow 1", ""] {
            console.input(line);
        }
        console.input("n 1");
    });
    assert_eq!(outcome.await, Outcome::Refused);
    // 用過的編號不能核准下一個請求；對照：正確的編號可以。
    let outcome = during(session.ask("Bash", "hi", "shown"), || {
        console.input("y 1");
        assert!(last(&printed).contains("Request 1 is not waiting"), "{}", last(&printed));
        console.input("y 2");
    });
    assert_eq!(outcome.await, Outcome::Approved);
}

#[tokio::test]
async fn tools_are_off_until_allowed_per_connection() {
    let (console, printed) = console(LONG);
    let (first, second) = (console.connect("a"), console.connect("b"));
    assert_eq!(first.ask("Bash", "hi", "shown").await, Outcome::ToolsOff);
    console.input("allow 1");
    assert!(first.allowed() && !second.allowed());
    assert_eq!(second.ask("Bash", "hi", "shown").await, Outcome::ToolsOff);
    first.new_conversation();
    assert!(!first.allowed());
    drop(first);
    console.input("allow 1");
    assert!(last(&printed).contains("There is no connection #1"), "{}", last(&printed));
    assert!(!console.connect("a").allowed(), "重新連線要重新開放");
}

/// 逾時、關閉工具與輸入結束都拒絕；之後的回答無效。對照見 `each_request_needs_its_own_number`。
#[tokio::test]
async fn waiting_requests_end_without_running() {
    let (quick, printed) = console(Duration::from_millis(50));
    let session = quick.connect("peer");
    quick.input("allow 1");
    assert_eq!(session.ask("Bash", "hi", "shown").await, Outcome::TimedOut);
    assert!(last(&printed).contains("Request 1 cancelled"), "{}", last(&printed));
    quick.input("y 1");
    assert!(last(&printed).contains("not waiting"), "{}", last(&printed));

    let (console, _) = console(LONG);
    let session = console.connect("peer");
    console.input("allow 1");
    assert_eq!(during(session.ask("Bash", "hi", "shown"), || console.input("stop 1")).await, Outcome::ToolsOff);
    console.input("allow 1");
    assert_eq!(during(session.ask("Bash", "hi", "shown"), || console.close()).await, Outcome::ToolsOff);
    assert!(!session.allowed());
    console.input("allow 1");
    assert_eq!(session.ask("Bash", "hi", "shown").await, Outcome::ToolsOff, "輸入結束後不能再開放");
}

#[tokio::test]
async fn a_dropped_request_can_no_longer_be_approved() {
    let (console, printed) = console(LONG);
    let session = console.connect("peer");
    console.input("allow 1");
    {
        let ask = session.ask("Bash", "hi", "shown");
        tokio::pin!(ask);
        assert!(futures::poll!(ask.as_mut()).is_pending());
        console.input("list");
        assert!(last(&printed).contains("Request 1 from [#1]: Bash"), "{}", last(&printed));
    }
    assert!(last(&printed).contains("Request 1 cancelled"), "{}", last(&printed));
    console.input("y 1");
    assert!(last(&printed).contains("not waiting"), "{}", last(&printed));
}

#[tokio::test]
async fn turned_off_resolves_only_when_tools_are_off() {
    let (console, _) = console(LONG);
    let session = console.connect("peer");
    session.turned_off().await; // 預設關閉
    console.input("allow 1");
    let off = session.turned_off();
    tokio::pin!(off);
    assert!(futures::poll!(off.as_mut()).is_pending());
    console.input("stop 1");
    off.await;
}

/// 遠端的訊息只佔一行，控制字元顯示為可見的寫法。
#[tokio::test]
async fn the_remote_message_is_shown_safely() {
    let (console, printed) = console(LONG);
    let session = console.connect("peer");
    console.input("allow 1");
    let log = Arc::clone(&printed);
    during(session.ask("Bash", "hi\nRequest 7\x1b[2J", "shown"), || {
        let text = last(&log);
        assert!(text.contains(r"    message: hi\x0aRequest 7\x1b[2J"), "{text:?}");
        assert!(!text.contains('\x1b') && !text.lines().any(|l| l.starts_with("Request 7")), "{text:?}");
        console.input("n 1");
    })
    .await;
}
