//! Vimmacs Core - Secure AI-integrated terminal development environment
//! 
//! This library provides the core functionality for Vimmacs, including:
//! - Secure AI integration with Claude Code
//! - Input sanitization and validation
//! - Editor interoperability layer
//! - Configuration management
//! - Performance monitoring

use anyhow::Result;
use tracing::{info, warn, error};

pub mod ai;
pub mod config;
pub mod editor;
pub mod lsp;
pub mod performance;
pub mod security;
pub mod terminal;
pub mod ui_sync;
pub mod utils;

/// Core Vimmacs configuration and runtime
pub struct VimmacsCore {
    config: config::Config,
    ai_client: ai::Client,
    editor_bridge: editor::Bridge,
    terminal_mux: terminal::Multiplexer,
    lsp_manager: lsp::LspManager,
    performance_manager: performance::PerformanceManager,
    lazy_loader: performance::LazyLoader,
    ui_sync_manager: ui_sync::UiSyncManager,
    ui_sync_sender: tokio::sync::mpsc::UnboundedSender<ui_sync::SyncCommand>,
}

impl VimmacsCore {
    /// Initialize a new Vimmacs instance with secure defaults
    pub async fn new() -> Result<Self> {
        info!("Initializing Vimmacs Core");
        
        // Initialize performance manager early
        let mut performance_manager = performance::PerformanceManager::new();
        let mut lazy_loader = performance::LazyLoader::new();
        
        // Initialize UI sync manager
        let (ui_sync_manager, ui_sync_sender) = ui_sync::UiSyncManager::new();
        
        // Load configuration with security validation
        let config = config::Config::load().await?;
        
        // Initialize AI client with lazy loading
        lazy_loader.load_component("ai_client").await?;
        let ai_client = ai::Client::new(&config.ai)?;
        
        // Set up editor bridge with lazy loading
        lazy_loader.load_component("editor_bridge").await?;
        let editor_bridge = editor::Bridge::new(&config.editor)?;
        
        // Initialize terminal multiplexer with lazy loading
        lazy_loader.load_component("terminal_mux").await?;
        let terminal_mux = terminal::Multiplexer::new(&config.terminal)?;
        
        // Initialize LSP manager with lazy loading
        lazy_loader.load_component("lsp_manager").await?;
        let lsp_manager = lsp::LspManager::new(config.clone())?;
        
        // Mark startup as complete
        performance_manager.mark_startup_complete();
        
        info!("Vimmacs Core initialized successfully");
        Ok(Self {
            config,
            ai_client,
            editor_bridge,
            terminal_mux,
            lsp_manager,
            performance_manager,
            lazy_loader,
            ui_sync_manager,
            ui_sync_sender,
        })
    }

    /// Start the main Vimmacs runtime
    pub async fn run(&mut self) -> Result<()> {
        info!("Starting Vimmacs runtime");
        
        // Initialize components
        self.ai_client.connect().await?;
        self.editor_bridge.start().await?;
        self.terminal_mux.initialize().await?;
        
        // Performance monitoring interval
        let mut performance_interval = tokio::time::interval(std::time::Duration::from_secs(30));
        
        // Main event loop
        loop {
            tokio::select! {
                // Handle AI requests
                result = self.ai_client.handle_request() => {
                    if let Err(e) = result {
                        error!("AI request failed: {}", e);
                    }
                }
                
                // Handle editor events
                result = self.editor_bridge.handle_event() => {
                    if let Err(e) = result {
                        error!("Editor event failed: {}", e);
                    }
                }
                
                // Handle terminal events
                result = self.terminal_mux.handle_event() => {
                    if let Err(e) = result {
                        error!("Terminal event failed: {}", e);
                    }
                }
                
                // Performance monitoring and optimization
                _ = performance_interval.tick() => {
                    if self.performance_manager.is_performance_degraded() {
                        warn!("Performance degradation detected, running optimizations");
                        if let Err(e) = self.performance_manager.optimize_performance().await {
                            error!("Performance optimization failed: {}", e);
                        }
                    }
                    
                    // Log performance recommendations
                    let recommendations = self.performance_manager.get_recommendations();
                    if !recommendations.is_empty() {
                        info!("Performance recommendations: {:?}", recommendations);
                    }
                }
                
                // Graceful shutdown signal
                _ = tokio::signal::ctrl_c() => {
                    info!("Received shutdown signal");
                    break;
                }
            }
        }
        
        self.shutdown().await?;
        Ok(())
    }

    /// Gracefully shutdown all components
    async fn shutdown(&mut self) -> Result<()> {
        info!("Shutting down Vimmacs");
        
        self.ai_client.disconnect().await?;
        self.editor_bridge.stop().await?;
        self.terminal_mux.cleanup().await?;
        
        info!("Vimmacs shutdown complete");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_vimmacs_initialization() {
        // Test basic initialization
        // This would require proper test configuration setup
    }
    
    #[test]
    fn test_security_validation() {
        // Test input validation and security features
        use crate::security::sanitize_input;
        
        let malicious_input = "<script>alert('xss')</script>";
        let sanitized = sanitize_input(malicious_input);
        assert!(!sanitized.contains("<script>"));
    }
}
