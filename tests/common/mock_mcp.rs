use anyhow::Result;
use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use atoma::domain::ports::{ToolCallResult, ToolPort};

/// A mock MCP registry that returns predefined tool results.
///
/// It also records what each call was given, because the questions a test asks of a
/// tool call are usually about the arguments rather than the answer: what a `$ref`
/// resolved to, and whether a call a server must never see reached one at all.
pub struct MockMcpRegistry {
    tools: Vec<Value>,
    responses: HashMap<String, String>,
    session_ends_tools: std::collections::HashSet<String>,
    calls: Arc<Mutex<Vec<(String, Value)>>>,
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
            session_ends_tools: std::collections::HashSet::new(),
            calls: Arc::new(Mutex::new(Vec::new())),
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

    /// Make every call wait until `parties` calls are in flight together.
    pub fn with_barrier(mut self, parties: usize) -> Self {
        self.barrier = Some(Arc::new(tokio::sync::Barrier::new(parties)));
        self
    }

    /// The calls this registry was given, in the order they arrived, as (tool, arguments).
    ///
    /// A handle rather than a read of the registry, because the registry itself is moved
    /// into the factory a run builds its tools from.
    pub fn calls(&self) -> Arc<Mutex<Vec<(String, Value)>>> {
        self.calls.clone()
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
        arguments: &Value,
    ) -> Result<ToolCallResult> {
        self.calls
            .lock()
            .unwrap()
            .push((prefixed_name.to_string(), arguments.clone()));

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
            session_ends,
            ..Default::default()
        })
    }
}
