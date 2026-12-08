//! MCP Server Handler Implementation
//!
//! This module implements the ServerHandler trait to handle MCP protocol messages
//! and route tool calls to the appropriate implementations.

use async_trait::async_trait;
use rust_mcp_sdk::schema::{
    schema_utils::CallToolError, CallToolRequestParams, CallToolResult, ListToolsResult,
    PaginatedRequestParams, RpcError, ToolAnnotations,
};
use rust_mcp_sdk::{mcp_server::ServerHandler, McpServer};
use std::sync::Arc;

use crate::tools::TreesitterTools;

/// Custom handler for tree-sitter MCP server
pub struct TreesitterServerHandler;

impl Default for TreesitterServerHandler {
    fn default() -> Self {
        Self
    }
}

impl TreesitterServerHandler {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl ServerHandler for TreesitterServerHandler {
    async fn handle_list_tools_request(
        &self,
        _request: Option<PaginatedRequestParams>,
        _runtime: Arc<dyn McpServer>,
    ) -> Result<ListToolsResult, RpcError> {
        let mut tools = TreesitterTools::tools();
        for tool in &mut tools {
            if matches!(
                tool.name.as_str(),
                "view_code" | "code_map" | "query_pattern" | "symbol_at_line"
            ) {
                tool.annotations
                    .get_or_insert_with(ToolAnnotations::default)
                    .read_only_hint = Some(true);
            }
        }
        Ok(ListToolsResult {
            tools,
            meta: None,
            next_cursor: None,
        })
    }

    async fn handle_call_tool_request(
        &self,
        request: CallToolRequestParams,
        _runtime: Arc<dyn McpServer>,
    ) -> Result<CallToolResult, CallToolError> {
        log::info!("Calling tool: {}", request.name);

        // Convert request params into the TreesitterTools enum
        let tool: TreesitterTools = TreesitterTools::try_from(request)?;

        // Match the tool variant and execute its corresponding logic
        match tool {
            TreesitterTools::ViewCode(t) => t.call_tool(),
            TreesitterTools::CodeMap(t) => t.call_tool(),
            TreesitterTools::FindUsages(t) => t.call_tool(),
            TreesitterTools::FormatReferences(t) => t.call_tool(),
            TreesitterTools::FormatDiagnostics(t) => t.call_tool(),
            TreesitterTools::MinimalEditContext(t) => t.call_tool(),
            TreesitterTools::CallGraph(t) => t.call_tool(),
            TreesitterTools::SymbolAtLine(t) => t.call_tool(),
            TreesitterTools::ParseDiff(t) => t.call_tool(),
            TreesitterTools::AffectedByDiff(t) => t.call_tool(),
            TreesitterTools::PreviewImpact(t) => t.call_tool(),
            TreesitterTools::QueryPattern(t) => t.call_tool(),
            TreesitterTools::RelevantTests(t) => t.call_tool(),
            TreesitterTools::VerifyEdit(t) => t.call_tool(),
            TreesitterTools::ReviewContext(t) => t.call_tool(),
            TreesitterTools::TemplateContext(t) => t.call_tool(),
            TreesitterTools::TypeMap(t) => t.call_tool(),
        }
    }
}
