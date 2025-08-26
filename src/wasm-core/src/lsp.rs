//! WebAssembly LSP (Language Server Protocol) integration

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, warn};

/// WebAssembly LSP manager for language server integration
#[derive(Debug, Clone)]
pub struct WasmLspManager {
    language_servers: HashMap<String, LanguageServerInfo>,
    active_requests: HashMap<String, LspRequest>,
}

/// Language server information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageServerInfo {
    pub name: String,
    pub language: String,
    pub capabilities: Vec<String>,
    pub status: ServerStatus,
    pub last_activity: i64,
}

/// LSP request structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LspRequest {
    pub id: String,
    pub method: String,
    pub params: serde_json::Value,
    pub timestamp: i64,
}

/// LSP response structure  
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LspResponse {
    pub id: String,
    pub result: Option<serde_json::Value>,
    pub error: Option<LspError>,
}

/// LSP error information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LspError {
    pub code: i32,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

/// Server status enumeration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerStatus {
    Starting,
    Running, 
    Stopping,
    Stopped,
    Error(String),
}

impl WasmLspManager {
    /// Create a new WebAssembly LSP manager
    pub fn new() -> Self {
        debug!("Initializing WebAssembly LSP manager");
        
        Self {
            language_servers: HashMap::new(),
            active_requests: HashMap::new(),
        }
    }
    
    /// Initialize language servers
    pub fn initialize_servers(&mut self) -> Result<()> {
        debug!("Initializing language servers for WebAssembly");
        
        // Register supported language servers
        let servers = vec![
            LanguageServerInfo {
                name: "rust-analyzer".to_string(),
                language: "rust".to_string(),
                capabilities: vec![
                    "completion".to_string(),
                    "hover".to_string(),
                    "definition".to_string(),
                    "references".to_string(),
                    "formatting".to_string(),
                    "diagnostics".to_string(),
                ],
                status: ServerStatus::Stopped,
                last_activity: chrono::Utc::now().timestamp(),
            },
            LanguageServerInfo {
                name: "typescript-language-server".to_string(),
                language: "typescript".to_string(),
                capabilities: vec![
                    "completion".to_string(),
                    "hover".to_string(),
                    "definition".to_string(),
                    "references".to_string(),
                    "formatting".to_string(),
                    "diagnostics".to_string(),
                ],
                status: ServerStatus::Stopped,
                last_activity: chrono::Utc::now().timestamp(),
            },
            LanguageServerInfo {
                name: "pylsp".to_string(),
                language: "python".to_string(),
                capabilities: vec![
                    "completion".to_string(),
                    "hover".to_string(),
                    "definition".to_string(),
                    "references".to_string(),
                    "formatting".to_string(),
                    "diagnostics".to_string(),
                ],
                status: ServerStatus::Stopped,
                last_activity: chrono::Utc::now().timestamp(),
            },
        ];
        
        for server in servers {
            self.language_servers.insert(server.language.clone(), server);
        }
        
        debug!("Registered {} language servers", self.language_servers.len());
        Ok(())
    }
    
    /// Send an LSP request
    pub async fn send_request(
        &mut self, 
        language: &str, 
        method: &str, 
        params: serde_json::Value
    ) -> Result<LspResponse> {
        debug!("Sending LSP request: {} for {}", method, language);
        
        let server = self.language_servers.get(language)
            .ok_or_else(|| anyhow::anyhow!("Language server not found: {}", language))?;
        
        let request_id = uuid::Uuid::new_v4().to_string();
        let request = LspRequest {
            id: request_id.clone(),
            method: method.to_string(),
            params,
            timestamp: chrono::Utc::now().timestamp(),
        };
        
        self.active_requests.insert(request_id.clone(), request);
        
        // In a real implementation, this would send the request to the actual LSP server
        // For WebAssembly, we simulate the response
        let response = self.simulate_lsp_response(&request_id, method, language).await?;
        
        self.active_requests.remove(&request_id);
        Ok(response)
    }
    
    /// Get language server status
    pub fn get_server_status(&self, language: &str) -> Option<&ServerStatus> {
        self.language_servers.get(language)
            .map(|server| &server.status)
    }
    
    /// Get all registered language servers
    pub fn get_language_servers(&self) -> &HashMap<String, LanguageServerInfo> {
        &self.language_servers
    }
    
    /// Check if a language is supported
    pub fn is_language_supported(&self, language: &str) -> bool {
        self.language_servers.contains_key(language)
    }
    
    /// Get server capabilities for a language
    pub fn get_capabilities(&self, language: &str) -> Option<&Vec<String>> {
        self.language_servers.get(language)
            .map(|server| &server.capabilities)
    }
    
    /// Simulate LSP response (for WebAssembly environment)
    async fn simulate_lsp_response(
        &self,
        request_id: &str,
        method: &str,
        language: &str,
    ) -> Result<LspResponse> {
        debug!("Simulating LSP response for method: {}", method);
        
        // Add small delay to simulate network latency
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        
        let result = match method {
            "textDocument/completion" => Some(serde_json::json!({
                "isIncomplete": false,
                "items": [
                    {
                        "label": "println!",
                        "kind": 15, // Snippet
                        "detail": "println! macro",
                        "documentation": "Prints to stdout with newline",
                        "insertText": "println!(\"{}\")"
                    },
                    {
                        "label": "format!",
                        "kind": 15,
                        "detail": "format! macro", 
                        "documentation": "Format string with arguments",
                        "insertText": "format!(\"{}\")"
                    }
                ]
            })),
            
            "textDocument/hover" => Some(serde_json::json!({
                "contents": {
                    "kind": "markdown",
                    "value": format!("**{}** language feature\n\nProvided by {}", 
                        method, language)
                },
                "range": {
                    "start": {"line": 0, "character": 0},
                    "end": {"line": 0, "character": 10}
                }
            })),
            
            "textDocument/definition" => Some(serde_json::json!({
                "uri": "file:///workspace/src/lib.rs",
                "range": {
                    "start": {"line": 42, "character": 4},
                    "end": {"line": 42, "character": 14}
                }
            })),
            
            "textDocument/references" => Some(serde_json::json!([
                {
                    "uri": "file:///workspace/src/main.rs",
                    "range": {
                        "start": {"line": 10, "character": 4},
                        "end": {"line": 10, "character": 14}
                    }
                },
                {
                    "uri": "file:///workspace/src/lib.rs",
                    "range": {
                        "start": {"line": 25, "character": 8},
                        "end": {"line": 25, "character": 18}
                    }
                }
            ])),
            
            "textDocument/formatting" => Some(serde_json::json!([
                {
                    "range": {
                        "start": {"line": 0, "character": 0},
                        "end": {"line": 100, "character": 0}
                    },
                    "newText": "// Formatted code would be here\nfn main() {\n    println!(\"Hello, world!\");\n}\n"
                }
            ])),
            
            "textDocument/publishDiagnostics" => Some(serde_json::json!({
                "uri": "file:///workspace/src/main.rs",
                "diagnostics": [
                    {
                        "range": {
                            "start": {"line": 5, "character": 10},
                            "end": {"line": 5, "character": 15}
                        },
                        "severity": 1, // Error
                        "code": "E0425",
                        "source": "rustc",
                        "message": "cannot find value `x` in this scope"
                    },
                    {
                        "range": {
                            "start": {"line": 12, "character": 8},
                            "end": {"line": 12, "character": 9}
                        },
                        "severity": 2, // Warning
                        "code": "unused_variables",
                        "source": "rustc", 
                        "message": "unused variable: `y`"
                    }
                ]
            })),
            
            "textDocument/codeAction" => Some(serde_json::json!([
                {
                    "title": "Add `use std::collections::HashMap;`",
                    "kind": "quickfix",
                    "diagnostics": [],
                    "edit": {
                        "changes": {
                            "file:///workspace/src/main.rs": [
                                {
                                    "range": {
                                        "start": {"line": 0, "character": 0},
                                        "end": {"line": 0, "character": 0}
                                    },
                                    "newText": "use std::collections::HashMap;\n"
                                }
                            ]
                        }
                    }
                },
                {
                    "title": "Extract to function",
                    "kind": "refactor.extract",
                    "command": {
                        "title": "Extract to function",
                        "command": "rust-analyzer.extractFunction",
                        "arguments": []
                    }
                }
            ])),
            
            _ => {
                warn!("Unsupported LSP method: {}", method);
                None
            }
        };
        
        Ok(LspResponse {
            id: request_id.to_string(),
            result,
            error: if result.is_none() {
                Some(LspError {
                    code: -32601,
                    message: format!("Method not found: {}", method),
                    data: None,
                })
            } else {
                None
            },
        })
    }
    
    /// Get LSP statistics
    pub fn get_stats(&self) -> HashMap<String, serde_json::Value> {
        let mut stats = HashMap::new();
        
        stats.insert(
            "total_servers".to_string(),
            serde_json::Value::from(self.language_servers.len())
        );
        
        stats.insert(
            "active_requests".to_string(),
            serde_json::Value::from(self.active_requests.len())
        );
        
        let running_servers = self.language_servers
            .values()
            .filter(|s| matches!(s.status, ServerStatus::Running))
            .count();
        
        stats.insert(
            "running_servers".to_string(),
            serde_json::Value::from(running_servers)
        );
        
        let supported_languages: Vec<&String> = self.language_servers.keys().collect();
        stats.insert(
            "supported_languages".to_string(),
            serde_json::Value::from(supported_languages)
        );
        
        stats
    }
}

impl Default for WasmLspManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lsp_manager_creation() {
        let manager = WasmLspManager::new();
        assert_eq!(manager.language_servers.len(), 0);
        assert_eq!(manager.active_requests.len(), 0);
    }

    #[test]
    fn test_server_initialization() {
        let mut manager = WasmLspManager::new();
        let result = manager.initialize_servers();
        
        assert!(result.is_ok());
        assert!(manager.is_language_supported("rust"));
        assert!(manager.is_language_supported("typescript"));
        assert!(manager.is_language_supported("python"));
        assert!(!manager.is_language_supported("unknown"));
    }

    #[tokio::test]
    async fn test_lsp_request() {
        let mut manager = WasmLspManager::new();
        manager.initialize_servers().unwrap();
        
        let params = serde_json::json!({
            "textDocument": {
                "uri": "file:///workspace/src/main.rs"
            },
            "position": {
                "line": 5,
                "character": 10
            }
        });
        
        let response = manager.send_request("rust", "textDocument/completion", params).await;
        
        assert!(response.is_ok());
        let resp = response.unwrap();
        assert!(resp.result.is_some());
        assert!(resp.error.is_none());
    }

    #[test]
    fn test_server_capabilities() {
        let mut manager = WasmLspManager::new();
        manager.initialize_servers().unwrap();
        
        let rust_capabilities = manager.get_capabilities("rust");
        assert!(rust_capabilities.is_some());
        
        let capabilities = rust_capabilities.unwrap();
        assert!(capabilities.contains(&"completion".to_string()));
        assert!(capabilities.contains(&"hover".to_string()));
        assert!(capabilities.contains(&"definition".to_string()));
    }

    #[test]
    fn test_lsp_stats() {
        let mut manager = WasmLspManager::new();
        manager.initialize_servers().unwrap();
        
        let stats = manager.get_stats();
        assert_eq!(stats.get("total_servers").unwrap().as_u64(), Some(3));
        assert_eq!(stats.get("active_requests").unwrap().as_u64(), Some(0));
    }
}