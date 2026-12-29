use super::stops;

#[test]
fn only_permanent_client_errors_stop_the_push_stream() {
    for status in [400, 401, 403, 404, 405, 410] {
        assert!(stops(status, false), "{status}");
    }
    assert!(stops(405, true));
    assert!(!stops(404, true), "session 失效：下一次請求會重新初始化");
    for status in [200, 204, 302, 408, 429, 500, 503] {
        assert!(!stops(status, false), "{status}");
    }
}
