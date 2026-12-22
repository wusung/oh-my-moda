use super::follow_up;
use crate::tool::skill::SkillLaunch;
use oh_my_moda_model::traits::Generation;

fn message(text: &str) -> Generation {
    Generation { thinking: Vec::new(), usage: None, text: text.to_string(), tool_calls: Vec::new() }
}

#[test]
fn full_text_is_resent_once_it_left_the_conversation() {
    let launch = SkillLaunch { name: "s".into(), args: String::new(), content: "FULL".into() };
    let reminder = "Skill /s is already loaded above; instructions unchanged.";
    assert_eq!(follow_up(&launch, &[message("hi")]), "FULL");
    assert_eq!(follow_up(&launch, &[message("FULL"), message("hi")]), reminder);
    // 只剩提醒或摘要（原文已被壓縮掉）時不算仍在。
    assert_eq!(follow_up(&launch, &[message(reminder), message("summary of FULL")]), "FULL");
}
