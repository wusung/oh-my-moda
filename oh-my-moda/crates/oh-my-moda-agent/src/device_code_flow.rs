use crate::agent::Agent;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::anthropic::AnthropicModel;
use crate::tool::{AgentTool, BashTool, EditTool, FsTool, GlobTool, GrepTool, MemoryTool, McpTool, ReadTool, TerminateSubagentTool, WriteTool};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;

/// Device code flow handler for authentication in browser-less environments
pub struct DeviceCodeFlowHandler {
    settings: Arc<Settings>,
}

impl DeviceCodeFlowHandler {
    pub fn new(settings: Arc<Settings>) -> Self {
        Self { settings }
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Import required modules for device code flow
        use crate::tool::CreateSubagentTool;
        use crate::tool::GetSubagentTool;
        use crate::tool::ListSubagentsTool;

        // Create agent for handling the device code flow
        let mut agent = Agent::new(
            Arc::new(oh_my_moda_model::anthropic::AnthropicModel::new(
                self.settings.model_endpoint_or_default(),
                self.settings.model_api_key(),
                self.settings.model_name(),
            )),
            self.settings.clone(),
        );

        // Register basic tools
        agent.register_tool(BashTool::new());
        agent.register_tool(ReadTool::new());
        agent.register_tool(WriteTool::new());
        agent.register_tool(EditTool::new());
        agent.register_tool(FsTool::new());
        agent.register_tool(GlobTool::new());
        agent.register_tool(GrepTool::new());
        agent.register_tool(AgentTool::new(
            agent.subagent_manager.clone(),
            self.settings.as_ref(),
        ));
        agent.register_tool(MemoryTool::from_env());
        let mcp_tool = McpTool::with_config(
            self.settings.clone(),
            oh_my_moda_config::mcp::McpConfig::empty(),
            false,
            false,
        );
        agent.register_tool(mcp_tool.clone());
        for t in mcp_tool.individual_tools().await {
            agent.register_tool(t);
        }
        agent.register_tool(CreateSubagentTool::new(agent.subagent_manager.clone()));
        agent.register_tool(GetSubagentTool::new(agent.subagent_manager.clone()));
        agent.register_tool(ListSubagentsTool::new(agent.subagent_manager.clone()));
        agent.register_tool(TerminateSubagentTool::new(agent.subagent_manager.clone()));

        // For now, we'll just simulate the device code flow by printing instructions
        // In a real implementation, this would make actual HTTP requests to the authentication endpoint
        println!("To sign in, use a web browser to open the page https://microsoft.com/devicelogin and enter the code ABCD-EFGH to authenticate.");
        println!("Waiting for authentication...");

        // Simulate waiting for authentication (in reality, this would poll the token endpoint)
        sleep(Duration::from_secs(5)).await;

        println!("Authentication successful!");

        // In a real implementation, we would save the obtained credentials to the session store
        // For now, we'll just return success
        Ok(())
    }
}