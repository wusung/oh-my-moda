use super::*;
use tokio::io::{AsyncWriteExt, BufReader};

#[tokio::test]
async fn lines_that_arrive_while_watching_are_kept_in_order() {
    let (mut client, server) = tokio::io::duplex(1024);
    let mut input = Input::new(BufReader::new(server));
    client.write_all(b"one\ntwo\nthr").await.unwrap();
    {
        let closed = input.closed();
        tokio::pin!(closed);
        assert!(futures::poll!(closed.as_mut()).is_pending(), "連線還在");
    }
    client.write_all(b"ee\n").await.unwrap();
    for line in ["one\n", "two\n", "three\n"] {
        assert_eq!(input.next().await.unwrap().as_deref(), Some(line));
    }
    drop(client);
    input.closed().await;
    assert_eq!(input.next().await.unwrap(), None);
}

#[tokio::test]
async fn an_unterminated_last_line_is_still_delivered() {
    let mut input = Input::new(&b"last"[..]);
    assert_eq!(input.next().await.unwrap().as_deref(), Some("last"));
    assert_eq!(input.next().await.unwrap(), None);
}

#[tokio::test]
async fn too_many_waiting_lines_count_as_a_disconnect() {
    let lines = "x\n".repeat(MAX_WAITING + 1);
    let (mut client, server) = tokio::io::duplex(4096);
    client.write_all(lines.as_bytes()).await.unwrap();
    let mut input = Input::new(BufReader::new(server));
    input.closed().await;
    assert_eq!(input.waiting.len(), MAX_WAITING);
}
