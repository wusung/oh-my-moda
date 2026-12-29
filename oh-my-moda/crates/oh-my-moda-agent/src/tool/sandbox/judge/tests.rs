use super::*;
use futures::future::join_all;

/// 記錄每次詢問的參數，讓出執行權後才回答。
fn judge(answer: Answer) -> (Judge, Arc<Mutex<Vec<Value>>>) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&asked);
    let judge = Judge::with("curl x", move |args| {
        log.lock().unwrap().push(args);
        Box::pin(async move {
            tokio::task::yield_now().await;
            answer
        })
    });
    (judge, asked)
}

#[tokio::test]
async fn simultaneous_connections_to_one_target_share_one_question() {
    let (judge, asked) = judge(Answer::Allow);
    let answers = join_all((0..5).map(|_| judge.ask("a.test", 443))).await;
    assert_eq!(answers, [Answer::Allow; 5]);
    assert_eq!(*asked.lock().unwrap(), [json!({"host": "a.test", "port": 443, "command": "curl x"})]);
    // 對照：不同連接埠或主機各問一次。
    judge.ask("a.test", 80).await;
    judge.ask("b.test", 443).await;
    assert_eq!(asked.lock().unwrap().len(), 3);
}

#[tokio::test]
async fn targets_over_the_limit_are_refused_without_asking() {
    let (judge, asked) = judge(Answer::Allow);
    for port in 1..=20 {
        assert_eq!(judge.ask("a.test", port).await, Answer::Allow, "{port}");
    }
    assert_eq!(judge.ask("a.test", 21).await, Answer::Unavailable);
    assert_eq!(asked.lock().unwrap().len(), 20);
    // 已經問過的目標不受上限影響。
    assert_eq!(judge.ask("a.test", 1).await, Answer::Allow);
    assert_eq!(asked.lock().unwrap().len(), 20);
}

#[tokio::test]
async fn a_failure_is_not_asked_again() {
    let (judge, asked) = judge(Answer::Unavailable);
    for _ in 0..2 {
        assert_eq!(judge.ask("a.test", 443).await, Answer::Unavailable);
    }
    assert_eq!(asked.lock().unwrap().len(), 1);
}
