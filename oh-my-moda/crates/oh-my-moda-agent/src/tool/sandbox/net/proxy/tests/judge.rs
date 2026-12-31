//! auto 模式下未列入的主機由分類器決定（SA-336 D）。

use super::*;
use crate::tool::sandbox::judge::Judge;

fn auto(answer: Option<Answer>) -> Arc<Policy> {
    Arc::new(Policy {
        rules: rules::Rules::default(),
        mode: PermissionMode::Auto,
        upstream: None,
        no_proxy: Vec::new(),
        judge: answer.map(|answer| Judge::with("curl x", move |_| Box::pin(async move { answer }))),
        ticket: None,
    })
}

#[test]
fn the_answer_decides_whether_the_target_is_reached() {
    for (answer, reason) in [
        (Some(Answer::Allow), None),
        (Some(Answer::Denied), Some(Reason::ClassifierDenied)),
        (Some(Answer::Unavailable), Some(Reason::ClassifierUnavailable)),
        (None, Some(Reason::NotAllowed)),
    ] {
        let (stub_port, seen) = http_stub();
        let (proxy, port) = proxy_port(auto(answer));
        let reply = exchange(port, format!("GET http://127.0.0.1:{stub_port}/ HTTP/1.1\r\n\r\n").as_bytes());
        let status = if reason.is_some() { "HTTP/1.1 403" } else { "HTTP/1.1 200" };
        assert!(reply.starts_with(status), "{answer:?}：{reply}");
        assert_eq!(seen.lock().unwrap().len(), usize::from(reason.is_none()), "{answer:?}");
        assert_eq!(proxy.blocked().iter().map(|b| b.reason).collect::<Vec<_>>(), Vec::from_iter(reason), "{answer:?}");
    }
}

/// 分類器允許後才查 DNS；名稱解析到回送位址時仍拒絕。
#[tokio::test]
async fn allowed_names_are_still_checked_after_resolving() {
    for (answer, lookups, reason) in [(Answer::Allow, 1, Reason::LoopbackName), (Answer::Denied, 0, Reason::ClassifierDenied)] {
        let (count, blocked) = (AtomicUsize::new(0), StdMutex::new(Vec::new()));
        let route = decide_with(&auto(Some(answer)), &blocked, "stub.test", 443, |_, port| {
            count.fetch_add(1, Ordering::SeqCst);
            async move { vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port))] }
        })
        .await;
        assert!(matches!(route, Err(refusal) if refusal.status == 403), "{answer:?}");
        assert_eq!(count.load(Ordering::SeqCst), lookups, "{answer:?}");
        check_blocked(reason, &blocked);
    }
}
