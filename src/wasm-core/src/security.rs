//! WebAssembly security management and validation

use crate::config::WasmConfig;
use crate::WasmCommand;
use anyhow::{anyhow, Result};
use ring::digest;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, warn};

/// WebAssembly security manager
#[derive(Debug, Clone)]
pub struct WasmSecurityManager {
    config: WasmConfig,
    command_history: HashMap<String, CommandMetadata>,
    blocked_commands: Vec<String>,
    max_command_rate: u32,
}

/// Metadata for command tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
struct CommandMetadata {
    count: u32,
    last_executed: i64,
    total_payload_size: usize,
}

/// Security validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityValidation {
    pub valid: bool,
    pub reason: Option<String>,
    pub risk_score: u8, // 0-100, where 100 is highest risk
}

impl WasmSecurityManager {
    /// Create a new security manager
    pub fn new(config: &WasmConfig) -> Result<Self> {
        debug!("Initializing WebAssembly security manager");
        
        Ok(Self {
            config: config.clone(),
            command_history: HashMap::new(),
            blocked_commands: vec![
                "eval".to_string(),
                "exec".to_string(),
                "system".to_string(),
                "shell".to_string(),
                "spawn".to_string(),
            ],
            max_command_rate: 100, // Commands per minute
        })
    }
    
    /// Validate configuration security
    pub fn validate_config(&self, config: &WasmConfig) -> Result<SecurityValidation> {
        debug!("Validating configuration security");
        
        let mut risk_score = 0u8;
        let mut issues = Vec::new();
        
        // Check payload size limits
        if config.security.max_payload_size > 10 * 1024 * 1024 {
            risk_score += 20;
            issues.push("Large payload size limit".to_string());
        }
        
        // Check if input sanitization is disabled
        if !config.security.sanitize_inputs {
            risk_score += 30;
            issues.push("Input sanitization disabled".to_string());
        }
        
        // Check if network is enabled
        if config.network.enable_network {
            risk_score += 15;
            issues.push("Network operations enabled".to_string());
        }
        
        // Check file size limits
        if config.filesystem.max_file_size > 100 * 1024 * 1024 {
            risk_score += 10;
            issues.push("Large file size limit".to_string());
        }
        
        // Check session timeout
        if config.security.session_timeout > 24 * 3600 {
            risk_score += 5;
            issues.push("Long session timeout".to_string());
        }
        
        let validation = SecurityValidation {
            valid: risk_score < 50, // Fail if risk score is too high
            reason: if issues.is_empty() {
                None
            } else {
                Some(issues.join("; "))
            },
            risk_score,
        };
        
        debug!("Configuration validation result: {:?}", validation);
        Ok(validation)
    }
    
    /// Validate a command before execution
    pub fn validate_command(&mut self, command: &WasmCommand) -> Result<SecurityValidation> {
        debug!("Validating command: {}", command.command_type);
        
        let mut risk_score = 0u8;
        let mut issues = Vec::new();
        
        // Check if command type is blocked
        if self.blocked_commands.contains(&command.command_type) {
            return Ok(SecurityValidation {
                valid: false,
                reason: Some(format!("Blocked command type: {}", command.command_type)),
                risk_score: 100,
            });
        }
        
        // Check payload size
        let payload_size = serde_json::to_string(&command.payload)?.len();
        if payload_size > self.config.security.max_payload_size {
            return Ok(SecurityValidation {
                valid: false,
                reason: Some(format!(
                    "Payload too large: {} bytes (max: {})", 
                    payload_size, 
                    self.config.security.max_payload_size
                )),
                risk_score: 90,
            });
        }
        
        // Check command rate limiting
        let now = chrono::Utc::now().timestamp();
        if let Some(metadata) = self.command_history.get_mut(&command.session_id) {
            // Check if too many commands in recent time
            if now - metadata.last_executed < 60 && metadata.count > self.max_command_rate {
                return Ok(SecurityValidation {
                    valid: false,
                    reason: Some("Command rate limit exceeded".to_string()),
                    risk_score: 80,
                });
            }
            
            // Update metadata
            if now - metadata.last_executed > 60 {
                metadata.count = 1; // Reset counter after a minute
            } else {
                metadata.count += 1;
            }
            metadata.last_executed = now;
            metadata.total_payload_size += payload_size;
        } else {
            // First command for this session
            self.command_history.insert(
                command.session_id.clone(),
                CommandMetadata {
                    count: 1,
                    last_executed: now,
                    total_payload_size: payload_size,
                },
            );
        }
        
        // Analyze command content for suspicious patterns
        let command_str = serde_json::to_string(command)?;
        risk_score += self.analyze_command_content(&command_str);
        
        // Check file operations
        if command.command_type == "file_operation" {
            risk_score += self.analyze_file_operation(command)?;
        }
        
        let validation = SecurityValidation {
            valid: risk_score < 70,
            reason: if issues.is_empty() && risk_score >= 70 {
                Some(format!("High risk score: {}", risk_score))
            } else if !issues.is_empty() {
                Some(issues.join("; "))
            } else {
                None
            },
            risk_score,
        };
        
        debug!("Command validation result: {:?}", validation);
        Ok(validation)
    }
    
    /// Sanitize input string
    pub fn sanitize_input(&self, input: &str) -> String {
        if !self.config.security.sanitize_inputs {
            return input.to_string();
        }
        
        debug!("Sanitizing input ({} chars)", input.len());
        
        let mut sanitized = input.to_string();
        
        // Remove dangerous characters and patterns
        let dangerous_patterns = [
            r#"<script"#,
            r#"javascript:"#,
            r#"eval("#,
            r#"exec("#,
            r#"system("#,
            r#"__import__"#,
            r#"import("# ,
            r#"require("#,
            r#"process.env"#,
            r#"document.cookie"#,
            r#"window.location"#,
        ];
        
        for pattern in dangerous_patterns.iter() {
            sanitized = sanitized.replace(pattern, "[SANITIZED]");
        }
        
        // Remove control characters except common ones
        sanitized = sanitized
            .chars()
            .filter(|c| {
                c.is_ascii_graphic() 
                || *c == ' ' 
                || *c == '\n' 
                || *c == '\t' 
                || *c == '\r'
            })
            .collect();
        
        // Limit length
        if sanitized.len() > 1000 {
            sanitized.truncate(1000);
            sanitized.push_str("[TRUNCATED]");
        }
        
        debug!("Input sanitized ({} chars)", sanitized.len());
        sanitized
    }
    
    /// Calculate SHA-256 hash of data
    pub fn calculate_hash(&self, data: &[u8]) -> String {
        let hash = digest::digest(&digest::SHA256, data);
        hex::encode(hash.as_ref())
    }
    
    /// Verify data integrity using hash
    pub fn verify_hash(&self, data: &[u8], expected_hash: &str) -> bool {
        let actual_hash = self.calculate_hash(data);
        actual_hash == expected_hash
    }
    
    /// Generate a secure session token
    pub fn generate_session_token(&self) -> Result<String> {
        use rand::Rng;
        
        let mut rng = rand::thread_rng();
        let token_bytes: [u8; 32] = rng.gen();
        Ok(hex::encode(token_bytes))
    }
    
    /// Analyze command content for suspicious patterns
    fn analyze_command_content(&self, command_str: &str) -> u8 {
        let mut risk_score = 0u8;
        
        // Check for suspicious keywords
        let suspicious_patterns = [
            ("eval", 30),
            ("exec", 30),
            ("system", 25),
            ("shell", 20),
            ("import", 10),
            ("require", 10),
            ("__", 15), // Dunder methods
            ("process", 15),
            ("env", 10),
            ("password", 20),
            ("token", 15),
            ("secret", 20),
            ("key", 10),
            ("/etc/", 25),
            ("/proc/", 20),
            ("/sys/", 20),
            ("../", 15), // Path traversal
            ("..\\", 15), // Windows path traversal
        ];
        
        let command_lower = command_str.to_lowercase();
        
        for (pattern, score) in suspicious_patterns.iter() {
            if command_lower.contains(pattern) {
                risk_score = risk_score.saturating_add(*score);
                warn!("Suspicious pattern detected: {}", pattern);
            }
        }
        
        // Check for excessive length
        if command_str.len() > 10000 {
            risk_score = risk_score.saturating_add(20);
        }
        
        risk_score
    }
    
    /// Analyze file operation for security risks
    fn analyze_file_operation(&self, command: &WasmCommand) -> Result<u8> {
        let mut risk_score = 0u8;
        
        if let Some(path) = command.payload.get("path")
            .and_then(|v| v.as_str()) 
        {
            // Check if path is blocked
            if self.config.is_path_blocked(path) {
                risk_score = 100; // Block completely
                return Ok(risk_score);
            }
            
            // Check for path traversal
            if path.contains("../") || path.contains("..\\") {
                risk_score += 40;
            }
            
            // Check for system paths
            if path.starts_with("/etc/") 
                || path.starts_with("/proc/") 
                || path.starts_with("/sys/") 
                || path.starts_with("/dev/") 
            {
                risk_score += 30;
            }
            
            // Check file extension
            if let Some(extension) = std::path::Path::new(path)
                .extension()
                .and_then(|ext| ext.to_str()) 
            {
                if !self.config.is_extension_allowed(extension) {
                    risk_score += 25;
                }
                
                // Extra risk for executable extensions
                match extension.to_lowercase().as_str() {
                    "exe" | "dll" | "so" | "bin" => risk_score += 40,
                    "sh" | "bat" | "cmd" | "ps1" => risk_score += 30,
                    _ => {}
                }
            }
        }
        
        // Check operation type
        if let Some(operation) = command.payload.get("operation_type")
            .and_then(|v| v.as_str()) 
        {
            match operation {
                "delete" => risk_score += 10,
                "write" | "create" => risk_score += 5,
                _ => {}
            }
        }
        
        Ok(risk_score)
    }
    
    /// Get security statistics
    pub fn get_security_stats(&self) -> HashMap<String, serde_json::Value> {
        let mut stats = HashMap::new();
        
        stats.insert("total_sessions".to_string(), 
            serde_json::Value::from(self.command_history.len()));
        
        let total_commands: u32 = self.command_history.values()
            .map(|meta| meta.count)
            .sum();
        stats.insert("total_commands".to_string(), 
            serde_json::Value::from(total_commands));
        
        let total_payload_size: usize = self.command_history.values()
            .map(|meta| meta.total_payload_size)
            .sum();
        stats.insert("total_payload_size".to_string(), 
            serde_json::Value::from(total_payload_size));
        
        stats.insert("blocked_command_types".to_string(), 
            serde_json::Value::from(self.blocked_commands.len()));
        
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::WasmConfig;

    #[test]
    fn test_security_manager_creation() {
        let config = WasmConfig::default();
        let manager = WasmSecurityManager::new(&config);
        assert!(manager.is_ok());
    }

    #[test]
    fn test_input_sanitization() {
        let config = WasmConfig::default();
        let manager = WasmSecurityManager::new(&config).unwrap();
        
        let malicious_input = r#"<script>eval("bad code")</script>"#;
        let sanitized = manager.sanitize_input(malicious_input);
        
        assert!(!sanitized.contains("<script>"));
        assert!(!sanitized.contains("eval("));
        assert!(sanitized.contains("[SANITIZED]"));
    }

    #[test]
    fn test_command_validation() {
        let config = WasmConfig::default();
        let mut manager = WasmSecurityManager::new(&config).unwrap();
        
        let command = WasmCommand {
            id: "test-1".to_string(),
            command_type: "file_operation".to_string(),
            payload: serde_json::json!({
                "path": "/workspace/test.rs",
                "operation_type": "read"
            }),
            timestamp: chrono::Utc::now().timestamp(),
            session_id: "session-1".to_string(),
        };
        
        let validation = manager.validate_command(&command);
        assert!(validation.is_ok());
        assert!(validation.unwrap().valid);
    }

    #[test]
    fn test_blocked_command() {
        let config = WasmConfig::default();
        let mut manager = WasmSecurityManager::new(&config).unwrap();
        
        let command = WasmCommand {
            id: "test-2".to_string(),
            command_type: "eval".to_string(),
            payload: serde_json::json!({
                "code": "console.log('test')"
            }),
            timestamp: chrono::Utc::now().timestamp(),
            session_id: "session-1".to_string(),
        };
        
        let validation = manager.validate_command(&command);
        assert!(validation.is_ok());
        assert!(!validation.unwrap().valid);
    }

    #[test]
    fn test_hash_calculation() {
        let config = WasmConfig::default();
        let manager = WasmSecurityManager::new(&config).unwrap();
        
        let data = b"Hello, World!";
        let hash1 = manager.calculate_hash(data);
        let hash2 = manager.calculate_hash(data);
        
        assert_eq!(hash1, hash2);
        assert_eq!(hash1.len(), 64); // SHA-256 produces 64-char hex string
        
        assert!(manager.verify_hash(data, &hash1));
        assert!(!manager.verify_hash(b"Different data", &hash1));
    }
}