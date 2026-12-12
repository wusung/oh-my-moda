use crate::*;

pub(crate) fn run(instance_cmd: InstanceCommands) {
    match instance_cmd {
        InstanceCommands::List => {
            let instances = instance::list_instances();
            println!("{}", serde_json::to_string_pretty(&instances).unwrap());
        }
        InstanceCommands::Start { label } => {
            let result = instance::start_instance(&label);
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        }
        InstanceCommands::Stop { pane_id } => {
            let result = instance::stop_instance(&pane_id);
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        }
        InstanceCommands::Restart { pane_id } => {
            let result = instance::restart_instance(&pane_id);
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        }
        InstanceCommands::Logs { pane_id } => {
            let result = instance::logs_instance(&pane_id);
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        }
    }
}
