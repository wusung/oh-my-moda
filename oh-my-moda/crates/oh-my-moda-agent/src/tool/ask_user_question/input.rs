//! `AskUserQuestion` 的參數解析與檢查；不碰終端。

use serde_json::Value;
use std::collections::HashSet;

/// 已解析並檢查過的輸入。
pub(super) struct Input {
    pub questions: Vec<Asked>,
}

pub(super) struct Asked {
    pub question: String,
    pub header: String,
    pub options: Vec<Choice>,
    pub multi: bool,
}

pub(super) struct Choice {
    pub label: String,
    pub description: String,
}

/// 解析 `AskUserQuestion` 的 `args`，未通過回錯誤訊息。
pub(super) fn parse(args: &Value) -> Result<Input, String> {
    let qs = args
        .get("questions")
        .ok_or_else(|| "questions: required".to_string())?
        .as_array()
        .ok_or_else(|| "questions: expected array".to_string())?;
    if qs.is_empty() || qs.len() > 4 {
        return Err(format!("questions: expected 1 to 4 items, got {}", qs.len()));
    }
    let mut seen_texts = HashSet::new();
    let mut out = Vec::with_capacity(qs.len());
    for (i, q) in qs.iter().enumerate() {
        let prefix = format!("questions[{i}]");
        let obj = q.as_object().ok_or_else(|| format!("{prefix}: expected object"))?;
        let question = require_str(obj, "question", &prefix)?;
        let header = require_str(obj, "header", &prefix)?;
        if question.trim().is_empty() {
            return Err(format!("{prefix}.question: must not be blank"));
        }
        if header.trim().is_empty() {
            return Err(format!("{prefix}.header: must not be blank"));
        }
        if !seen_texts.insert(question.clone()) {
            return Err("Question texts must be unique, option labels must be unique within each question".to_string());
        }
        let options = obj
            .get("options")
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("{prefix}.options: expected array"))?;
        if options.len() < 2 {
            return Err(bad1());
        }
        if options.len() > 4 {
            return Err(format!("{prefix}.options: expected 2 to 4 items, got {}", options.len()));
        }
        let mut seen_labels = HashSet::new();
        let mut choices = Vec::with_capacity(options.len());
        for (j, o) in options.iter().enumerate() {
            let oprefix = format!("{prefix}.options[{j}]");
            let oobj = o.as_object().ok_or_else(|| format!("{oprefix}: expected object"))?;
            let label = require_str(oobj, "label", &oprefix)?;
            let description = require_str(oobj, "description", &oprefix)?;
            if label.trim().is_empty() {
                return Err(format!("{oprefix}.label: must not be blank"));
            }
            if description.trim().is_empty() {
                return Err(format!("{oprefix}.description: must not be blank"));
            }
            if !seen_labels.insert(label.clone()) {
                return Err("Question texts must be unique, option labels must be unique within each question".to_string());
            }
            choices.push(Choice {
                label: label.to_string(),
                description: description.to_string(),
            });
        }
        let multi = obj.get("multiSelect").and_then(|v| v.as_bool()).unwrap_or(false);
        out.push(Asked { question, header, options: choices, multi });
    }
    Ok(Input { questions: out })
}

fn require_str(
    obj: &serde_json::Map<String, Value>,
    key: &str,
    prefix: &str,
) -> Result<String, String> {
    obj.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("{prefix}.{key}: expected string"))
}

fn bad1() -> String {
    "This call included a question with fewer than 2 options, so it was rejected and the person never saw it. A question with a single option has no decision in it. Do not retry this call and do not invent a filler second option. Instead, state the one path you were going to offer as the approach you are taking, then continue with the task. If this call also contained questions with 2 to 4 options (each with distinct labels), you may re-ask those questions alone in a new call. Ask a question only when the person has at least two genuinely distinct choices."
        .to_string()
}

#[cfg(test)]
mod tests;
