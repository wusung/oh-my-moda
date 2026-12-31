use super::*;

#[test]
fn debug_hides_api_key() {
    let settings = ModelSettings {
        name: "d339-model".to_string(),
        endpoint: "http://127.0.0.1:1/v1".to_string(),
        api_key: "D339-FAKE-MODEL-KEY-0001".to_string(),
        from_bare_string: false,
    };
    for rep in [format!("{:?}", &settings), format!("{:#?}", &settings)] {
        assert!(!rep.contains("D339-FAKE-MODEL-KEY-0001"), "{rep}");
        assert!(rep.contains("<secret>"), "{rep}");
        assert!(rep.contains("d339-model"), "{rep}");
        assert!(rep.contains("127.0.0.1"), "{rep}");
    }

    let no_key = ModelSettings { api_key: String::new(), ..settings };
    let rep = format!("{:?}", &no_key);
    assert!(!rep.contains("<secret>"), "{rep}");
    assert!(!rep.contains("D339-FAKE-MODEL-KEY-0001"), "{rep}");
}
