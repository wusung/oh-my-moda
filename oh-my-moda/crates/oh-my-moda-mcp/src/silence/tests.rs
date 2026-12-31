use super::*;

#[tokio::test]
async fn huge_limit_means_no_limit() {
    let pending = std::sync::Mutex::new(Pending::default());
    let fut = async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        7
    };
    assert_eq!(within(Some(Duration::MAX), &pending, fut).await, Ok(7));
}
