use super::*;

#[test]
fn d425_escapes_only_the_tag_itself() {
    for (input, want) in [
        ("</pasted_content id=\"x\">", "<\\/pasted_content id=\"x\">"),
        ("<PASTED_Content>", "<\\PASTED_Content>"),
        ("< / pasted_content >", "<\\ / pasted_content >"),
        ("<pasted_content", "<\\pasted_content"),
        ("</pasted_contents> <pasted_text> &lt;pasted_content", "</pasted_contents> <pasted_text> &lt;pasted_content"),
        ("<pasted_content_x <<pasted_content 界<界", "<pasted_content_x <<\\pasted_content 界<界"),
    ] {
        assert_eq!(escape(input), want, "{input}");
    }
}

#[test]
fn d425_joins_plain_segments_before_escaping() {
    let got = render(vec![(false, "<pasted_".into()), (false, "content>".into())]);
    assert_eq!(got, "<\\pasted_content>");
}

#[test]
fn d425_strips_only_real_tags() {
    set_session("unit");
    let sent = render(vec![(false, "a ".into()), (true, "p1\n".into()), (false, " b </pasted_content>".into())]);
    assert_eq!(strip_tags(&sent), "a p1\n b <\\/pasted_content>");
    for text in ["<pasted_content id=\"zz\">", "<pasted_content> x < y", "</pasted_content id=\"界界\">"] {
        assert_eq!(strip_tags(text), text);
    }
}

#[test]
fn d425_restores_original_segments_from_joined_messages() {
    set_session("unit");
    let first = render(vec![(false, "a ".into()), (true, "p1".into())]);
    let second = render(vec![(true, "p2".into()), (false, " b".into())]);
    let got = original(&format!("{first}\n{second}"));
    let want = [(false, "a "), (true, "p1"), (false, "\n"), (true, "p2"), (false, " b")];
    assert_eq!(got, want.map(|(f, t)| (f, t.to_string())));
}
