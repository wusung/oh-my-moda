use oh_my_moda_agent::agent::Agent;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::moda::ModaModel;
use oh_my_moda_skills::register_example_tool;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    // In a real scenario, you would load settings and provide endpoint & API key.
    // For demonstration, we use a placeholder; this will error if not configured.
    // This example focuses on showing how to register the skill tool.

    // Create a dummy model (requires proper configuration to work).
    // Uncomment and adjust if you have a valid MODA endpoint and API key.
    /*
    let endpoint = "https://api.moda.ai/v1".to_string();
    let api_key = std::env::var("MODA_API_KEY").expect("MODA_API_KEY not set");
    let model = Arc::new(ModaModel::new(endpoint, Some(api_key)));
    */

    // For the purpose of this example, we'll create an agent with a placeholder model
    // that implements the Model trait. Since creating a full mock is beyond scope,
    // we'll just demonstrate the registration API.

    // Create an agent with a placeholder model and default settings.
    let model = Arc::new(ModaModel::new(
        "https://api.moda.ai/v1".to_string(),
        Some("dummy-key".to_string()),
    ));
    let settings = Arc::new(Settings::default());
    let mut agent = Agent::new(model, settings);

    // Register the example tool from the skills crate.
    oh_my_moda_skills::register_example_tool(&mut agent);

    // Verify the tool is registered.
    if agent.tools.contains_key("example") {
        println!("✅ Example tool successfully registered!");
    } else {
        println!("❌ Failed to register example tool.");
    }
}
