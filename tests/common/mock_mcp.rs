use anyhow::Result;
use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use atoma::domain::ports::{ToolCallResult, ToolPort};

/// A mock MCP registry that returns predefined tool results.
pub struct MockMcpRegistry {
    tools: Vec<Value>,
    responses: HashMap<String, String>,
    images: HashMap<String, Vec<Value>>,
    session_ends_tools: std::collections::HashSet<String>,
    /// When set, a call waits here until this many calls are inside at the same time.
    ///
    /// The one way to tell concurrent dispatch from serial dispatch without measuring
    /// the clock: a serial implementation never gets the second call in, so the wait
    /// times out and the tool answers with an error the test can see.
    barrier: Option<Arc<tokio::sync::Barrier>>,
}

impl MockMcpRegistry {
    pub fn new() -> Self {
        Self {
            tools: Vec::new(),
            responses: HashMap::new(),
            images: HashMap::new(),
            session_ends_tools: std::collections::HashSet::new(),
            barrier: None,
        }
    }

    /// Register a tool definition visible to the LLM.
    pub fn with_tool(mut self, name: &str, description: &str) -> Self {
        let tool = serde_json::json!({
            "type": "function",
            "function": {
                "name": name,
                "description": description,
                "parameters": {
                    "type": "object",
                    "properties": {}
                }
            }
        });
        self.tools.push(tool);
        self
    }

    /// Register a fixed response for a tool call.
    pub fn with_response(mut self, tool_name: &str, result: &str) -> Self {
        self.responses
            .insert(tool_name.to_string(), result.to_string());
        self
    }

    /// Have a tool answer with a picture of `base64_len` characters beside its text.
    pub fn with_image(mut self, tool_name: &str, base64_len: usize) -> Self {
        let image = serde_json::json!({
            "type": "image",
            "data": "A".repeat(base64_len),
            "mimeType": "image/png",
        });
        self.images.insert(tool_name.to_string(), vec![image]);
        self
    }

    /// Make every call wait until `parties` calls are in flight together.
    pub fn with_barrier(mut self, parties: usize) -> Self {
        self.barrier = Some(Arc::new(tokio::sync::Barrier::new(parties)));
        self
    }
}

#[async_trait]
impl ToolPort for MockMcpRegistry {
    fn tool_definitions(&self) -> Vec<Value> {
        self.tools.clone()
    }

    /// One fixed server, because that is what this mock is: a registry with a list of
    /// tools and no routing beyond it. Named so a caller counting calls has something to
    /// count against, and `None` for a name it does not offer, which is what a real
    /// registry answers for a tool nobody serves.
    fn server_for(&self, prefixed_name: &str) -> Option<String> {
        self.responses
            .contains_key(prefixed_name)
            .then(|| "mock".to_string())
    }

    async fn call_tool(
        &self,
        _agent_name: &str,
        prefixed_name: &str,
        _arguments: &Value,
    ) -> Result<ToolCallResult> {
        if let Some(barrier) = &self.barrier {
            // Long enough for a slow machine to get the other call in, short enough
            // that a serial implementation fails the test rather than hanging it.
            if tokio::time::timeout(Duration::from_secs(5), barrier.wait())
                .await
                .is_err()
            {
                anyhow::bail!(
                    "MockMcpRegistry: this call waited 5s for another call to arrive and none did"
                );
            }
        }

        let content = self.responses.get(prefixed_name).cloned().ok_or_else(|| {
            anyhow::anyhow!("MockMcpRegistry: no response for tool '{}'", prefixed_name)
        })?;
        let session_ends = self.session_ends_tools.contains(prefixed_name);
        Ok(ToolCallResult {
            content,
            images: self.images.get(prefixed_name).cloned().unwrap_or_default(),
            session_ends,
            ..Default::default()
        })
    }
}
