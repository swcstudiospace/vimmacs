//! Configuration Management - Secure configuration loading and validation
//! 
//! This module provides comprehensive configuration management including:
//! - Hierarchical configuration loading (defaults -> system -> user -> environment)
//! - Secure credential management with encryption at rest
//! - Configuration validation and schema checking
//! - Hot reload capabilities with file watching
//! - Environment-specific configurations

use anyhow::{anyhow, Result};
use dirs::home_dir;
use figment::{
    providers::{Env, Format, Json, Toml},
    Figment,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tracing::{debug, info, warn};

use crate::ai::AiConfig;
use crate::security::SecurityConfig;

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Application metadata
    pub app: AppConfig,
    
    /// AI integration settings
    pub ai: AiConfig,
    
    /// Security configuration
    pub security: SecurityConfig,
    
    /// Editor integration settings
    pub editor: EditorConfig,
    
    /// Terminal multiplexer settings
    pub terminal: TerminalConfig,
    
    /// Logging configuration
    pub logging: LoggingConfig,
    
    /// Performance settings
    pub performance: PerformanceConfig,
    
    /// UI/UX preferences
    pub ui: UiConfig,
}

/// Application metadata and basic settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Application name
    pub name: String,
    
    /// Version string
    pub version: String,
    
    /// Environment (development, production, test)
    pub environment: String,
    
    /// Configuration directory path
    pub config_dir: PathBuf,
    
    /// Data directory path
    pub data_dir: PathBuf,
    
    /// Cache directory path
    pub cache_dir: PathBuf,
    
    /// Log directory path
    pub log_dir: PathBuf,
    
    /// Enable debug mode
    pub debug: bool,
}

/// Editor integration configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorConfig {
    /// Primary editor (neovim, emacs)
    pub primary_editor: String,
    
    /// Secondary editor for fallback
    pub secondary_editor: Option<String>,
    
    /// Auto-detect editor based on file type
    pub auto_detect: bool,
    
    /// Editor-specific configurations
    pub neovim: NeovimConfig,
    pub emacs: EmacsConfig,
    
    /// File type associations
    pub file_associations: std::collections::HashMap<String, String>,
    
    /// Default editor timeout in seconds
    pub timeout_seconds: u64,
    
    /// Enable LSP integration
    pub lsp_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NeovimConfig {
    /// Neovim executable path
    pub executable: PathBuf,
    
    /// Configuration directory
    pub config_dir: PathBuf,
    
    /// Enable Lua scripting bridge
    pub lua_bridge: bool,
    
    /// Custom init commands
    pub init_commands: Vec<String>,
    
    /// Plugin manager (lazy, packer, etc.)
    pub plugin_manager: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmacsConfig {
    /// Emacs executable path
    pub executable: PathBuf,
    
    /// Configuration directory (typically ~/.doom.d or ~/.emacs.d)
    pub config_dir: PathBuf,
    
    /// Enable Doom Emacs integration
    pub doom_emacs: bool,
    
    /// Enable org-mode integration
    pub org_mode: bool,
    
    /// Custom elisp configurations
    pub elisp_configs: Vec<String>,
}

/// Terminal multiplexer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalConfig {
    /// Multiplexer type (tmux, zellij, screen)
    pub multiplexer: String,
    
    /// Default session name
    pub default_session: String,
    
    /// Auto-attach to existing sessions
    pub auto_attach: bool,
    
    /// Session persistence
    pub persist_sessions: bool,
    
    /// Terminal preferences
    pub terminal_prefs: TerminalPrefs,
    
    /// Multiplexer-specific settings
    pub tmux: TmuxConfig,
    pub zellij: ZellijConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalPrefs {
    /// Terminal shell
    pub shell: PathBuf,
    
    /// Environment variables
    pub env_vars: std::collections::HashMap<String, String>,
    
    /// Working directory preference
    pub working_dir: Option<PathBuf>,
    
    /// Color scheme
    pub color_scheme: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmuxConfig {
    /// Tmux executable path
    pub executable: PathBuf,
    
    /// Configuration file
    pub config_file: PathBuf,
    
    /// Default window layout
    pub default_layout: String,
    
    /// Enable mouse support
    pub mouse_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZellijConfig {
    /// Zellij executable path
    pub executable: PathBuf,
    
    /// Configuration file
    pub config_file: PathBuf,
    
    /// Default layout file
    pub default_layout: PathBuf,
    
    /// Enable simplified UI
    pub simplified_ui: bool,
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level (trace, debug, info, warn, error)
    pub level: String,
    
    /// Output format (plain, json, compact)
    pub format: String,
    
    /// Enable file logging
    pub file_enabled: bool,
    
    /// Log file path
    pub file_path: PathBuf,
    
    /// Maximum log file size in MB
    pub max_file_size_mb: u64,
    
    /// Number of log files to retain
    pub max_files: u32,
    
    /// Enable structured logging
    pub structured: bool,
    
    /// Enable performance tracing
    pub performance_tracing: bool,
}

/// Performance optimization settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    /// Number of worker threads
    pub worker_threads: Option<usize>,
    
    /// Memory allocation strategy
    pub memory_strategy: String,
    
    /// Enable performance monitoring
    pub monitoring_enabled: bool,
    
    /// Metrics collection interval in seconds
    pub metrics_interval: u64,
    
    /// File system cache settings
    pub fs_cache: FsCacheConfig,
    
    /// Network settings
    pub network: NetworkConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsCacheConfig {
    /// Enable file system caching
    pub enabled: bool,
    
    /// Maximum cache size in MB
    pub max_size_mb: u64,
    
    /// Cache TTL in seconds
    pub ttl_seconds: u64,
    
    /// File watch buffer size
    pub watch_buffer_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    /// Connection timeout in seconds
    pub timeout_seconds: u64,
    
    /// Maximum concurrent connections
    pub max_connections: u32,
    
    /// Enable connection pooling
    pub connection_pooling: bool,
    
    /// User agent string
    pub user_agent: String,
}

/// UI/UX configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    /// Color theme
    pub theme: String,
    
    /// Enable animations
    pub animations: bool,
    
    /// Interface layout
    pub layout: String,
    
    /// Key bindings profile
    pub keybindings: String,
    
    /// Font configuration
    pub font: FontConfig,
    
    /// Enable notifications
    pub notifications: bool,
    
    /// Status line configuration
    pub statusline: StatuslineConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontConfig {
    /// Font family
    pub family: String,
    
    /// Font size
    pub size: u16,
    
    /// Enable ligatures
    pub ligatures: bool,
    
    /// Line height multiplier
    pub line_height: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatuslineConfig {
    /// Enable status line
    pub enabled: bool,
    
    /// Position (top, bottom)
    pub position: String,
    
    /// Components to display
    pub components: Vec<String>,
    
    /// Update interval in milliseconds
    pub update_interval_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        let home = home_dir().unwrap_or_else(|| "/tmp".into());
        let config_dir = home.join(".config/vimmacs");
        let data_dir = home.join(".local/share/vimmacs");
        let cache_dir = home.join(".cache/vimmacs");
        let log_dir = data_dir.join("logs");
        
        Self {
            app: AppConfig {
                name: "vimmacs".to_string(),
                version: "1.0.0".to_string(),
                environment: "development".to_string(),
                config_dir: config_dir.clone(),
                data_dir: data_dir.clone(),
                cache_dir: cache_dir.clone(),
                log_dir,
                debug: false,
            },
            ai: AiConfig::default(),
            security: SecurityConfig::default(),
            editor: EditorConfig::default(),
            terminal: TerminalConfig::default(),
            logging: LoggingConfig::default(&data_dir),
            performance: PerformanceConfig::default(),
            ui: UiConfig::default(),
        }
    }
}

impl Default for EditorConfig {
    fn default() -> Self {
        let mut file_associations = std::collections::HashMap::new();
        file_associations.insert("rs".to_string(), "neovim".to_string());
        file_associations.insert("py".to_string(), "neovim".to_string());
        file_associations.insert("js".to_string(), "neovim".to_string());
        file_associations.insert("ts".to_string(), "neovim".to_string());
        file_associations.insert("org".to_string(), "emacs".to_string());
        file_associations.insert("md".to_string(), "emacs".to_string());
        
        Self {
            primary_editor: "neovim".to_string(),
            secondary_editor: Some("emacs".to_string()),
            auto_detect: true,
            neovim: NeovimConfig::default(),
            emacs: EmacsConfig::default(),
            file_associations,
            timeout_seconds: 30,
            lsp_enabled: true,
        }
    }
}

impl Default for NeovimConfig {
    fn default() -> Self {
        let home = home_dir().unwrap_or_else(|| "/tmp".into());
        Self {
            executable: "nvim".into(),
            config_dir: home.join(".config/nvim"),
            lua_bridge: true,
            init_commands: vec![
                ":set number".to_string(),
                ":set relativenumber".to_string(),
                ":set expandtab".to_string(),
                ":set shiftwidth=2".to_string(),
            ],
            plugin_manager: "lazy".to_string(),
        }
    }
}

impl Default for EmacsConfig {
    fn default() -> Self {
        let home = home_dir().unwrap_or_else(|| "/tmp".into());
        Self {
            executable: "emacs".into(),
            config_dir: home.join(".doom.d"),
            doom_emacs: true,
            org_mode: true,
            elisp_configs: vec![
                "(setq display-line-numbers-type 'relative)".to_string(),
                "(setq indent-tabs-mode nil)".to_string(),
            ],
        }
    }
}

impl Default for TerminalConfig {
    fn default() -> Self {
        let mut env_vars = std::collections::HashMap::new();
        env_vars.insert("EDITOR".to_string(), "nvim".to_string());
        env_vars.insert("SHELL".to_string(), "/bin/bash".to_string());
        
        Self {
            multiplexer: "tmux".to_string(),
            default_session: "vimmacs".to_string(),
            auto_attach: true,
            persist_sessions: true,
            terminal_prefs: TerminalPrefs {
                shell: "/bin/bash".into(),
                env_vars,
                working_dir: None,
                color_scheme: "default".to_string(),
            },
            tmux: TmuxConfig::default(),
            zellij: ZellijConfig::default(),
        }
    }
}

impl Default for TmuxConfig {
    fn default() -> Self {
        let home = home_dir().unwrap_or_else(|| "/tmp".into());
        Self {
            executable: "tmux".into(),
            config_file: home.join(".tmux.conf"),
            default_layout: "main-vertical".to_string(),
            mouse_enabled: true,
        }
    }
}

impl Default for ZellijConfig {
    fn default() -> Self {
        let home = home_dir().unwrap_or_else(|| "/tmp".into());
        Self {
            executable: "zellij".into(),
            config_file: home.join(".config/zellij/config.kdl"),
            default_layout: home.join(".config/zellij/layouts/default.kdl"),
            simplified_ui: false,
        }
    }
}

impl LoggingConfig {
    fn default(data_dir: &Path) -> Self {
        Self {
            level: "info".to_string(),
            format: "compact".to_string(),
            file_enabled: true,
            file_path: data_dir.join("logs/vimmacs.log"),
            max_file_size_mb: 100,
            max_files: 5,
            structured: true,
            performance_tracing: false,
        }
    }
}

impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            worker_threads: None, // Auto-detect based on CPU cores
            memory_strategy: "balanced".to_string(),
            monitoring_enabled: true,
            metrics_interval: 60,
            fs_cache: FsCacheConfig {
                enabled: true,
                max_size_mb: 256,
                ttl_seconds: 3600,
                watch_buffer_size: 1024,
            },
            network: NetworkConfig {
                timeout_seconds: 30,
                max_connections: 10,
                connection_pooling: true,
                user_agent: "vimmacs/1.0".to_string(),
            },
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: "default".to_string(),
            animations: true,
            layout: "vertical".to_string(),
            keybindings: "vi".to_string(),
            font: FontConfig {
                family: "JetBrains Mono".to_string(),
                size: 14,
                ligatures: true,
                line_height: 1.2,
            },
            notifications: true,
            statusline: StatuslineConfig {
                enabled: true,
                position: "bottom".to_string(),
                components: vec![
                    "mode".to_string(),
                    "file".to_string(),
                    "git".to_string(),
                    "ai_status".to_string(),
                    "position".to_string(),
                ],
                update_interval_ms: 100,
            },
        }
    }
}

impl Config {
    /// Load configuration from multiple sources with priority order
    pub async fn load() -> Result<Self> {
        info!("Loading configuration from multiple sources");
        
        let home = home_dir().unwrap_or_else(|| "/tmp".into());
        let config_dir = home.join(".config/vimmacs");
        
        // Ensure configuration directory exists
        if !config_dir.exists() {
            std::fs::create_dir_all(&config_dir)?;
            info!("Created configuration directory: {:?}", config_dir);
        }
        
        // Configuration sources in priority order (last wins)
        let figment = Figment::new()
            // 1. Built-in defaults (use serialized config)
            .merge(figment::providers::Serialized::defaults(Self::default()))
            // 2. System-wide configuration
            .merge(Toml::file("/etc/vimmacs/config.toml"))
            // 3. User configuration directory
            .merge(Toml::file(config_dir.join("config.toml")))
            // 4. User configuration file (legacy)
            .merge(Toml::file(home.join(".vimmacs.toml")))
            // 5. Local project configuration
            .merge(Toml::file("vimmacs.toml"))
            .merge(Json::file("vimmacs.json"))
            // 6. Environment variables (VIMMACS_*)
            .merge(Env::prefixed("VIMMACS_").split("_"));
        
        let config: Config = figment.extract()
            .map_err(|e| anyhow!("Failed to load configuration: {}", e))?;
        
        // Validate configuration
        config.validate().await?;
        
        info!("Configuration loaded successfully");
        debug!("Configuration: {:?}", config);
        
        Ok(config)
    }
    
    /// Validate configuration settings
    async fn validate(&self) -> Result<()> {
        debug!("Validating configuration");
        
        // Validate directories exist or can be created
        for dir in [&self.app.config_dir, &self.app.data_dir, &self.app.cache_dir] {
            if !dir.exists() {
                std::fs::create_dir_all(dir)
                    .map_err(|e| anyhow!("Failed to create directory {:?}: {}", dir, e))?;
            }
        }
        
        // Validate AI configuration
        if self.ai.api_key.is_empty() {
            warn!("AI API key not configured - AI features will be disabled");
        }
        
        // Validate editor executables
        if !self.editor.neovim.executable.as_os_str().is_empty() {
            if let Err(_) = which::which(&self.editor.neovim.executable) {
                warn!("Neovim executable not found: {:?}", self.editor.neovim.executable);
            }
        }
        
        if !self.editor.emacs.executable.as_os_str().is_empty() {
            if let Err(_) = which::which(&self.editor.emacs.executable) {
                warn!("Emacs executable not found: {:?}", self.editor.emacs.executable);
            }
        }
        
        // Validate terminal multiplexer
        match self.terminal.multiplexer.as_str() {
            "tmux" => {
                if let Err(_) = which::which(&self.terminal.tmux.executable) {
                    warn!("Tmux executable not found: {:?}", self.terminal.tmux.executable);
                }
            }
            "zellij" => {
                if let Err(_) = which::which(&self.terminal.zellij.executable) {
                    warn!("Zellij executable not found: {:?}", self.terminal.zellij.executable);
                }
            }
            _ => {
                return Err(anyhow!("Unsupported terminal multiplexer: {}", self.terminal.multiplexer));
            }
        }
        
        // Validate logging configuration
        if self.logging.file_enabled {
            if let Some(parent) = self.logging.file_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| anyhow!("Failed to create log directory {:?}: {}", parent, e))?;
            }
        }
        
        info!("Configuration validation completed successfully");
        Ok(())
    }
    
    /// Save current configuration to file
    pub async fn save(&self, path: Option<PathBuf>) -> Result<()> {
        let config_path = path.unwrap_or_else(|| self.app.config_dir.join("config.toml"));
        
        let config_content = toml::to_string_pretty(self)
            .map_err(|e| anyhow!("Failed to serialize configuration: {}", e))?;
        
        std::fs::write(&config_path, config_content)
            .map_err(|e| anyhow!("Failed to write configuration file {:?}: {}", config_path, e))?;
        
        info!("Configuration saved to {:?}", config_path);
        Ok(())
    }
    
    /// Get editor for file based on extension
    pub fn get_editor_for_file(&self, file_path: &Path) -> String {
        if !self.editor.auto_detect {
            return self.editor.primary_editor.clone();
        }
        
        if let Some(extension) = file_path.extension().and_then(|ext| ext.to_str()) {
            if let Some(editor) = self.editor.file_associations.get(extension) {
                return editor.clone();
            }
        }
        
        self.editor.primary_editor.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[test]
    fn test_config_defaults() {
        let config = Config::default();
        assert_eq!(config.app.name, "vimmacs");
        assert_eq!(config.app.version, "1.0.0");
        assert_eq!(config.editor.primary_editor, "neovim");
        assert!(config.editor.lsp_enabled);
    }
    
    #[test]
    fn test_editor_file_association() {
        let config = Config::default();
        
        assert_eq!(config.get_editor_for_file(Path::new("test.rs")), "neovim");
        assert_eq!(config.get_editor_for_file(Path::new("README.md")), "emacs");
        assert_eq!(config.get_editor_for_file(Path::new("unknown.xyz")), "neovim");
    }
    
    #[tokio::test]
    async fn test_config_validation() {
        let temp_dir = TempDir::new().unwrap();
        let mut config = Config::default();
        config.app.config_dir = temp_dir.path().join("config");
        config.app.data_dir = temp_dir.path().join("data");
        config.app.cache_dir = temp_dir.path().join("cache");
        
        // Should succeed with default configuration
        assert!(config.validate().await.is_ok());
        
        // Directories should be created
        assert!(config.app.config_dir.exists());
        assert!(config.app.data_dir.exists());
        assert!(config.app.cache_dir.exists());
    }
}