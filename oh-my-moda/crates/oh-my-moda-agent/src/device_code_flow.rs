use crate::agent::Agent;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::anthropic::AnthropicModel;
use crate::tool::{AgentTool, BashTool, EditTool, FsTool, GlobTool, GrepTool, MemoryTool, McpTool, ReadTool, TerminateSubagentTool, WriteTool, WebFetchTool};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use reqwest;

/// Device code flow handler for authentication in browser-less environments
pub struct DeviceCodeFlowHandler {
    settings: Arc<Settings>,
}

#[derive(Debug, Deserialize, Serialize)]
struct DeviceCodeResponse {
    device_code: String,
    user_code: String,
    verification_uri: String,
    #[serde(rename = "verification_uri_complete")]
    verification_uri_complete: Option<String>,
    expires_in: u64,
    interval: u64,
}

#[derive(Debug, Deserialize, Serialize)]
struct TokenResponse {
    access_token: String,
    token_type: String,
    expires_in: u64,
    ext_expires_in: Option<u64>,
    #[serde(default)]
    scope: String,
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
        agent.register_tool(AgentTool::new());
        agent.register_tool(MemoryTool::from_env());
        agent.register_tool(McpTool::with_config(
            self.settings.clone(),
            oh_my_moda_config::mcp::McpConfig::empty(),
            false,
            false,
        ));
        agent.register_tool(CreateSubagentTool::new(agent.subagent_manager.clone()));
        agent.register_tool(GetSubagentTool::new(agent.subagent_manager.clone()));
        agent.register_tool(ListSubagentsTool::new(agent.subagent_manager.clone()));
        agent.register_tool(TerminateSubagentTool::new(agent.subagent_manager.clone()));
        agent.register_tool(WebFetchTool::new());

        // Get device code flow settings from configuration, with fallbacks to defaults
        let device_code_endpoint = if !self.settings.device_code_flow.device_code_endpoint.is_empty() {
            &self.settings.device_code_flow.device_code_endpoint
        } else {
            "https://login.microsoftonline.com/common/oauth2/v2.0/devicecode"
        };
        let token_endpoint = if !self.settings.device_code_flow.token_endpoint.is_empty() {
            &self.settings.device_code_flow.token_endpoint
        } else {
            "https://login.microsoftonline.com/common/oauth2/v2.0/token"
        };

        // Use client ID from configuration, with fallback to known public Azure CLI client ID
        let client_id = if !self.settings.device_code_flow.client_id.is_empty() {
            &self.settings.device_code_flow.client_id
        } else {
            "04b07795-8ddb-461a-bbee-02f9e1bf7b46"
        };
        let scope = if !self.settings.device_code_flow.scope.is_empty() {
            &self.settings.device_code_flow.scope
        } else {
            "https://management.core.windows.net/.default" // Azure ARM scope
        };

        // Request device code
        println!("To sign in, use a web browser to open the page https://microsoft.com/devicelogin and enter the code ABCD-EFGH to authenticate.");
        println!("Waiting for authentication...");

        let client = reqwest::Client::new();
        let form_params = vec![
            ("client_id", client_id),
            ("scope", scope),
        ];

        let device_code_response = client
            .post(device_code_endpoint)
            .form(&form_params)
            .send()
            .await?
            .json::<DeviceCodeResponse>()
            .await?;

        // Display the actual verification URL and code from the response
        println!("{}", device_code_response.verification_uri);
        println!("{}", device_code_response.user_code);

        // Start polling for token
        let interval = Duration::from_secs(device_code_response.interval);
        let start = std::time::Instant::now();
        let timeout = Duration::from_secs(device_code_response.expires_in);

        loop {
            // Check if we've timed out
            if start.elapsed() > timeout {
                return Err("Device code flow timed out".into());
            }

            // Request token
            let token_form_params = vec![
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("device_code", &device_code_response.device_code),
                ("client_id", client_id),
            ];

            let token_response = client
                .post(token_endpoint)
                .form(&token_form_params)
                .send()
                .await?;

            // Parse the response as JSON first
            let response_json = token_response.json::<serde_json::Value>().await?;
            
            // Check if it's an error response
            if let Some(error) = response_json.get("error").and_then(|e| e.as_str()) {
                match error {
                    "authorization_pending" => {
                        // User hasn't completed authentication yet, continue polling
                        sleep(interval).await;
                        continue;
                    }
                    "authorization_declined" => {
                        return Err("User declined the authorization request".into());
                    }
                    "bad_verification_code" => {
                        return Err("Invalid device code".into());
                    }
                    "expired_token" => {
                        return Err("Device code has expired".into());
                    }
                    "unsupported_grant_type" => {
                        return Err("Unsupported grant type".into());
                    }
                    _ => {
                        // For other errors, we might want to retry or fail based on the error
                        eprintln!("Unexpected error: {}", error);
                        sleep(interval).await;
                        continue;
                    }
                }
            } else {
                // If no error field, try to parse as a successful token response
                let token_data = serde_json::from_value::<TokenResponse>(response_json)?;
                
                // Successfully obtained token
                // Save the credentials to the session store
                self.save_credentials(&token_data.access_token).await?;

                println!("Authentication successful!");
                break;
            }
        }

        Ok(())
    }

    async fn save_credentials(&self, access_token: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Store the access token in the session store
        use crate::cli_session_store::{SessionStore, SessionError};

        let store = SessionStore::with_default_dir();
        
        // Generate a session ID based on current timestamp for simplicity
        let session_id = format!("device_code_{}", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or(std::time::Duration::from_secs(0))
            .as_secs());
        
        let uuid = Uuid::parse_str(&session_id).unwrap_or_else(|| Uuid::new_v4());
        let mut record = SessionRecord {
            id: uuid.to_string(),
            created_unix: now_unix(),
            last_used_unix: now_unix(),
            runs: 1,
            pr: None,
            name: None,
            cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
            access_token: Some(access_token.to_string()),
        };
        let serialized = serde_json::to_string_pretty(&record)
            .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
        SessionStore::atomic_write(&store.record_path(&uuid), &serialized)?;
        
        Ok(())
    }

        // For this implementation, we'll just verify the session store is accessible
        let _ = store.list_sessions();

        Ok(())
    }
}
