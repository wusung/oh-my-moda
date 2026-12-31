use super::*;

#[derive(Debug)]
struct TlsRejected {
    reason: &'static str,
    subject: String,
}

impl std::fmt::Display for TlsRejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (subject: {})", self.reason, self.subject)
    }
}

impl std::error::Error for TlsRejected {}

#[test]
fn error_chain_shows_tls_reason_and_subject() {
    let tls = TlsRejected {
        reason: "certificate is not a CA",
        subject: "CN=internal-ca.example.com".to_string(),
    };
    let io_err = std::io::Error::new(std::io::ErrorKind::InvalidData, tls);
    let chain = error_chain(&io_err);
    assert!(
        chain.contains("certificate is not a CA"),
        "chain: {}",
        chain
    );
    assert!(
        chain.contains("CN=internal-ca.example.com"),
        "chain: {}",
        chain
    );
}

#[test]
fn describe_shows_error_source_chain() {
    let timeouts = ClientTimeouts {
        connect: Duration::from_secs(10),
        read: Duration::from_secs(120),
        ..Default::default()
    };
    let rt = tokio::runtime::Runtime::new().unwrap();
    let err = rt
        .block_on(reqwest::Client::new().get("http://127.0.0.1:1/").send())
        .unwrap_err();
    let msg = timeouts
        .describe("request to", "http://127.0.0.1:1/", &err)
        .to_string();
    assert!(
        msg.contains("error sending request") || msg.contains("connection refused"),
        "msg: {}",
        msg
    );
    // source 鏈應被逐層揭露（不只最外層訊息）。
    assert!(
        msg.contains(" <- ") || msg.contains("connection refused"),
        "msg: {}",
        msg
    );
}
