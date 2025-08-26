//! WebAssembly utility functions and helpers

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, warn};

/// WebAssembly-compatible utility functions
pub struct WasmUtils;

/// File information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: String,
    pub size: u64,
    pub modified: i64,
    pub is_directory: bool,
    pub extension: Option<String>,
    pub mime_type: Option<String>,
}

/// System information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub platform: String,
    pub arch: String,
    pub memory_usage: u64,
    pub timestamp: i64,
}

impl WasmUtils {
    /// Get file extension from path
    pub fn get_file_extension(path: &str) -> Option<String> {
        std::path::Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase())
    }
    
    /// Get MIME type from file extension
    pub fn get_mime_type(extension: &str) -> Option<String> {
        let mime_types = [
            ("rs", "text/x-rust"),
            ("js", "application/javascript"),
            ("ts", "application/typescript"),
            ("py", "text/x-python"),
            ("html", "text/html"),
            ("css", "text/css"),
            ("json", "application/json"),
            ("xml", "application/xml"),
            ("md", "text/markdown"),
            ("txt", "text/plain"),
            ("toml", "application/toml"),
            ("yaml", "application/yaml"),
            ("yml", "application/yaml"),
            ("png", "image/png"),
            ("jpg", "image/jpeg"),
            ("jpeg", "image/jpeg"),
            ("gif", "image/gif"),
            ("svg", "image/svg+xml"),
            ("pdf", "application/pdf"),
            ("zip", "application/zip"),
        ];
        
        mime_types.iter()
            .find(|(ext, _)| ext == &extension.to_lowercase())
            .map(|(_, mime)| mime.to_string())
    }
    
    /// Validate file path for security
    pub fn is_safe_path(path: &str) -> bool {
        // Check for path traversal attempts
        if path.contains("../") || path.contains("..\\") {
            return false;
        }
        
        // Check for absolute paths to system directories
        let dangerous_paths = [
            "/etc/",
            "/proc/",
            "/sys/",
            "/dev/",
            "/boot/",
            "/root/",
            "C:\\Windows\\",
            "C:\\System32\\",
        ];
        
        for dangerous in dangerous_paths.iter() {
            if path.starts_with(dangerous) {
                return false;
            }
        }
        
        // Check for null bytes
        if path.contains('\0') {
            return false;
        }
        
        true
    }
    
    /// Sanitize filename for filesystem
    pub fn sanitize_filename(filename: &str) -> String {
        debug!("Sanitizing filename: {}", filename);
        
        let invalid_chars = ['<', '>', ':', '"', '|', '?', '*', '/', '\\', '\0'];
        let mut sanitized = String::new();
        
        for ch in filename.chars() {
            if invalid_chars.contains(&ch) || ch.is_control() {
                sanitized.push('_');
            } else {
                sanitized.push(ch);
            }
        }
        
        // Limit length
        if sanitized.len() > 255 {
            sanitized.truncate(252);
            sanitized.push_str("...");
        }
        
        // Ensure it's not empty or just dots
        if sanitized.is_empty() || sanitized.chars().all(|c| c == '.') {
            sanitized = "unnamed".to_string();
        }
        
        debug!("Sanitized filename: {}", sanitized);
        sanitized
    }
    
    /// Format file size in human-readable format
    pub fn format_file_size(size: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
        const THRESHOLD: f64 = 1024.0;
        
        if size == 0 {
            return "0 B".to_string();
        }
        
        let size_f = size as f64;
        let exp = (size_f.ln() / THRESHOLD.ln()).floor() as usize;
        let exp = exp.min(UNITS.len() - 1);
        
        let size_in_unit = size_f / THRESHOLD.powi(exp as i32);
        
        if exp == 0 {
            format!("{} {}", size, UNITS[exp])
        } else {
            format!("{:.1} {}", size_in_unit, UNITS[exp])
        }
    }
    
    /// Parse command line arguments
    pub fn parse_args(args: &str) -> Vec<String> {
        if args.trim().is_empty() {
            return Vec::new();
        }
        
        let mut result = Vec::new();
        let mut current = String::new();
        let mut in_quotes = false;
        let mut escape_next = false;
        
        for ch in args.chars() {
            if escape_next {
                current.push(ch);
                escape_next = false;
            } else if ch == '\\' {
                escape_next = true;
            } else if ch == '"' && !in_quotes {
                in_quotes = true;
            } else if ch == '"' && in_quotes {
                in_quotes = false;
            } else if ch == ' ' && !in_quotes {
                if !current.is_empty() {
                    result.push(current);
                    current = String::new();
                }
            } else {
                current.push(ch);
            }
        }
        
        if !current.is_empty() {
            result.push(current);
        }
        
        result
    }
    
    /// Generate unique identifier
    pub fn generate_id() -> String {
        uuid::Uuid::new_v4().to_string()
    }
    
    /// Get current timestamp in milliseconds
    pub fn current_timestamp_ms() -> i64 {
        chrono::Utc::now().timestamp_millis()
    }
    
    /// Get current timestamp in seconds
    pub fn current_timestamp() -> i64 {
        chrono::Utc::now().timestamp()
    }
    
    /// Format duration in human-readable format
    pub fn format_duration(duration_ms: u64) -> String {
        let duration_s = duration_ms / 1000;
        
        if duration_s < 60 {
            format!("{}s", duration_s)
        } else if duration_s < 3600 {
            let minutes = duration_s / 60;
            let seconds = duration_s % 60;
            if seconds == 0 {
                format!("{}m", minutes)
            } else {
                format!("{}m {}s", minutes, seconds)
            }
        } else {
            let hours = duration_s / 3600;
            let minutes = (duration_s % 3600) / 60;
            if minutes == 0 {
                format!("{}h", hours)
            } else {
                format!("{}h {}m", hours, minutes)
            }
        }
    }
    
    /// Convert bytes to hexadecimal string
    pub fn bytes_to_hex(bytes: &[u8]) -> String {
        hex::encode(bytes)
    }
    
    /// Convert hexadecimal string to bytes
    pub fn hex_to_bytes(hex: &str) -> Result<Vec<u8>> {
        hex::decode(hex).map_err(|e| anyhow::anyhow!("Invalid hex string: {}", e))
    }
    
    /// Truncate string to specified length
    pub fn truncate_string(s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            s.to_string()
        } else {
            let mut truncated = s.chars().take(max_len.saturating_sub(3)).collect::<String>();
            truncated.push_str("...");
            truncated
        }
    }
    
    /// Escape special characters for JSON
    pub fn escape_json_string(s: &str) -> String {
        s.chars()
            .map(|c| match c {
                '"' => "\\\"".to_string(),
                '\\' => "\\\\".to_string(), 
                '\n' => "\\n".to_string(),
                '\r' => "\\r".to_string(),
                '\t' => "\\t".to_string(),
                c if c.is_control() => format!("\\u{:04x}", c as u32),
                c => c.to_string(),
            })
            .collect()
    }
    
    /// Simple template substitution
    pub fn substitute_template(template: &str, variables: &HashMap<String, String>) -> String {
        let mut result = template.to_string();
        
        for (key, value) in variables {
            let placeholder = format!("{{{}}}", key);
            result = result.replace(&placeholder, value);
        }
        
        result
    }
    
    /// Check if string is valid UTF-8
    pub fn is_valid_utf8(bytes: &[u8]) -> bool {
        std::str::from_utf8(bytes).is_ok()
    }
    
    /// Get language from file extension
    pub fn get_language_from_extension(extension: &str) -> Option<String> {
        let language_map = [
            ("rs", "rust"),
            ("js", "javascript"),
            ("ts", "typescript"),
            ("jsx", "javascript"),
            ("tsx", "typescript"),
            ("py", "python"),
            ("pyx", "python"),
            ("pyi", "python"),
            ("rb", "ruby"),
            ("go", "go"),
            ("java", "java"),
            ("kt", "kotlin"),
            ("kts", "kotlin"),
            ("cpp", "cpp"),
            ("cxx", "cpp"),
            ("cc", "cpp"),
            ("c", "c"),
            ("h", "c"),
            ("hpp", "cpp"),
            ("hxx", "cpp"),
            ("cs", "csharp"),
            ("php", "php"),
            ("swift", "swift"),
            ("scala", "scala"),
            ("ex", "elixir"),
            ("exs", "elixir"),
            ("erl", "erlang"),
            ("hrl", "erlang"),
            ("clj", "clojure"),
            ("cljs", "clojure"),
            ("sh", "bash"),
            ("bash", "bash"),
            ("zsh", "zsh"),
            ("fish", "fish"),
            ("ps1", "powershell"),
            ("sql", "sql"),
            ("html", "html"),
            ("htm", "html"),
            ("xml", "xml"),
            ("css", "css"),
            ("scss", "scss"),
            ("sass", "sass"),
            ("less", "less"),
            ("json", "json"),
            ("yaml", "yaml"),
            ("yml", "yaml"),
            ("toml", "toml"),
            ("md", "markdown"),
            ("txt", "plaintext"),
        ];
        
        language_map.iter()
            .find(|(ext, _)| ext == &extension.to_lowercase())
            .map(|(_, lang)| lang.to_string())
    }
}

/// WebAssembly performance monitoring utilities
pub struct WasmPerformanceMonitor {
    start_times: HashMap<String, i64>,
}

impl WasmPerformanceMonitor {
    pub fn new() -> Self {
        Self {
            start_times: HashMap::new(),
        }
    }
    
    /// Start timing an operation
    pub fn start_timer(&mut self, operation: &str) {
        self.start_times.insert(
            operation.to_string(),
            WasmUtils::current_timestamp_ms(),
        );
    }
    
    /// Stop timing an operation and return elapsed time
    pub fn stop_timer(&mut self, operation: &str) -> Option<u64> {
        if let Some(start_time) = self.start_times.remove(operation) {
            let elapsed = WasmUtils::current_timestamp_ms() - start_time;
            Some(elapsed as u64)
        } else {
            warn!("Timer not found for operation: {}", operation);
            None
        }
    }
    
    /// Get all active timers
    pub fn get_active_timers(&self) -> Vec<String> {
        self.start_times.keys().cloned().collect()
    }
}

impl Default for WasmPerformanceMonitor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_extension() {
        assert_eq!(WasmUtils::get_file_extension("test.rs"), Some("rs".to_string()));
        assert_eq!(WasmUtils::get_file_extension("test.js"), Some("js".to_string()));
        assert_eq!(WasmUtils::get_file_extension("test"), None);
        assert_eq!(WasmUtils::get_file_extension("test."), Some("".to_string()));
    }

    #[test]
    fn test_mime_type() {
        assert_eq!(WasmUtils::get_mime_type("rs"), Some("text/x-rust".to_string()));
        assert_eq!(WasmUtils::get_mime_type("js"), Some("application/javascript".to_string()));
        assert_eq!(WasmUtils::get_mime_type("unknown"), None);
    }

    #[test]
    fn test_safe_path() {
        assert!(WasmUtils::is_safe_path("workspace/file.rs"));
        assert!(WasmUtils::is_safe_path("./file.rs"));
        assert!(!WasmUtils::is_safe_path("../../../etc/passwd"));
        assert!(!WasmUtils::is_safe_path("/etc/passwd"));
        assert!(!WasmUtils::is_safe_path("file\0name"));
    }

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(WasmUtils::sanitize_filename("valid_file.rs"), "valid_file.rs");
        assert_eq!(WasmUtils::sanitize_filename("invalid<>file.rs"), "invalid__file.rs");
        assert_eq!(WasmUtils::sanitize_filename(""), "unnamed");
        assert_eq!(WasmUtils::sanitize_filename("..."), "unnamed");
    }

    #[test]
    fn test_format_file_size() {
        assert_eq!(WasmUtils::format_file_size(0), "0 B");
        assert_eq!(WasmUtils::format_file_size(1024), "1.0 KB");
        assert_eq!(WasmUtils::format_file_size(1024 * 1024), "1.0 MB");
        assert_eq!(WasmUtils::format_file_size(500), "500 B");
    }

    #[test]
    fn test_parse_args() {
        assert_eq!(WasmUtils::parse_args(""), Vec::<String>::new());
        assert_eq!(WasmUtils::parse_args("arg1 arg2"), vec!["arg1", "arg2"]);
        assert_eq!(WasmUtils::parse_args("\"quoted arg\" normal"), vec!["quoted arg", "normal"]);
        assert_eq!(WasmUtils::parse_args("escaped\\ space"), vec!["escaped space"]);
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(WasmUtils::format_duration(5000), "5s");
        assert_eq!(WasmUtils::format_duration(65000), "1m 5s");
        assert_eq!(WasmUtils::format_duration(3665000), "1h 1m");
        assert_eq!(WasmUtils::format_duration(3600000), "1h");
    }

    #[test]
    fn test_truncate_string() {
        assert_eq!(WasmUtils::truncate_string("hello", 10), "hello");
        assert_eq!(WasmUtils::truncate_string("hello world", 8), "hello...");
        assert_eq!(WasmUtils::truncate_string("hi", 10), "hi");
    }

    #[test]
    fn test_hex_conversion() {
        let bytes = vec![0x48, 0x65, 0x6c, 0x6c, 0x6f]; // "Hello"
        let hex = WasmUtils::bytes_to_hex(&bytes);
        assert_eq!(hex, "48656c6c6f");
        
        let decoded = WasmUtils::hex_to_bytes(&hex).unwrap();
        assert_eq!(decoded, bytes);
    }

    #[test]
    fn test_language_detection() {
        assert_eq!(WasmUtils::get_language_from_extension("rs"), Some("rust".to_string()));
        assert_eq!(WasmUtils::get_language_from_extension("js"), Some("javascript".to_string()));
        assert_eq!(WasmUtils::get_language_from_extension("unknown"), None);
    }

    #[test]
    fn test_performance_monitor() {
        let mut monitor = WasmPerformanceMonitor::new();
        
        monitor.start_timer("test_op");
        std::thread::sleep(std::time::Duration::from_millis(10));
        
        let elapsed = monitor.stop_timer("test_op");
        assert!(elapsed.is_some());
        assert!(elapsed.unwrap() >= 10);
        
        // Timer should be removed after stopping
        let elapsed_again = monitor.stop_timer("test_op");
        assert!(elapsed_again.is_none());
    }
}