// Every test binary compiles this module whole and uses a subset of it, so each helper
// is unused in at least one binary. Not a sign of dead code.
#![allow(dead_code)]

pub mod mock_llm;
pub mod mock_mcp;
