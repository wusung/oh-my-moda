use serde_json::Value;

/// Merge global arguments into tool call arguments (non-null globals act as defaults).
pub(super) fn merge_global_args(tool_args: &Value, arguments: Option<&Value>) -> Value {
    let mut merged_args = tool_args.clone();
    if let Some(global_args) = arguments {
        if let Some(tool_args) = merged_args.as_object_mut() {
            if let Some(global_obj) = global_args.as_object() {
                for (k, v) in global_obj {
                    // Only merge non-null global arguments as defaults
                    if !v.is_null() {
                        tool_args.entry(k.clone()).or_insert_with(|| v.clone());
                    }
                }
            }
        }
    }
    merged_args
}
