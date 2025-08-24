use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_server")]
    pub server: ServerConfig,
    
    #[serde(default = "default_runner")]
    pub runner: RunnerConfig,
    
    #[serde(default)]
    pub rungroups: Vec<RunGroupConfig>,
    
    #[serde(default = "default_metrics")]
    pub metrics: MetricsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    
    #[serde(default = "default_port")]
    pub port: u16,
    
    #[serde(default = "default_repository_path")]
    pub repository_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerConfig {
    #[serde(default = "default_memory_limit_mb")]
    pub memory_limit_mb: usize,
    
    #[serde(default = "default_execution_timeout_seconds")]
    pub execution_timeout_seconds: u64,
    
    #[serde(default = "default_cranelift_optimization")]
    pub cranelift_optimization: String,
    
    #[serde(default = "default_enable_caching")]
    pub enable_caching: bool,
    
    #[serde(default = "default_runtimes_path")]
    pub runtimes: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunGroupConfig {
    pub name: String,
    pub max_proc: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    #[serde(default = "default_metrics_enable")]
    pub enable: bool,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let config_path = std::env::var("UNIC0RN_CONFIG")
            .unwrap_or_else(|_| "server.toml".to_string());
        
        if Path::new(&config_path).exists() {
            let config_str = std::fs::read_to_string(&config_path)?;
            let mut config: Config = toml::from_str(&config_str)?;
            
            config.apply_env_overrides();
            config.ensure_default_rungroups();
            
            Ok(config)
        } else {
            let mut config = Config::default();
            config.apply_env_overrides();
            config.ensure_default_rungroups();
            Ok(config)
        }
    }
    
    fn apply_env_overrides(&mut self) {
        if let Ok(host) = std::env::var("UNIC0RN_SERVER_HOST") {
            self.server.host = host;
        }
        
        if let Ok(port) = std::env::var("UNIC0RN_SERVER_PORT") {
            if let Ok(port) = port.parse() {
                self.server.port = port;
            }
        }
        
        if let Ok(repo_path) = std::env::var("UNIC0RN_REPOSITORY_PATH") {
            self.server.repository_path = PathBuf::from(repo_path);
        }
        
        if let Ok(memory_limit) = std::env::var("UNIC0RN_MEMORY_LIMIT_MB") {
            if let Ok(limit) = memory_limit.parse() {
                self.runner.memory_limit_mb = limit;
            }
        }
        
        if let Ok(timeout) = std::env::var("UNIC0RN_EXECUTION_TIMEOUT_SECONDS") {
            if let Ok(timeout) = timeout.parse() {
                self.runner.execution_timeout_seconds = timeout;
            }
        }
        
        if let Ok(enable) = std::env::var("UNIC0RN_METRICS_ENABLE") {
            self.metrics.enable = enable.to_lowercase() == "true" || enable == "1";
        }
    }
    
    fn ensure_default_rungroups(&mut self) {
        if !self.rungroups.iter().any(|g| g.name == "~SYS") {
            self.rungroups.push(RunGroupConfig {
                name: "~SYS".to_string(),
                max_proc: None,
            });
        }
        
        if !self.rungroups.iter().any(|g| g.name == "~DISP") {
            self.rungroups.push(RunGroupConfig {
                name: "~DISP".to_string(),
                max_proc: Some(1),
            });
        }
        
        if !self.rungroups.iter().any(|g| g.name == "~STAIRS") {
            self.rungroups.push(RunGroupConfig {
                name: "~STAIRS".to_string(),
                max_proc: Some(1),
            });
        }
    }
    
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.server.port == 0 {
            anyhow::bail!("Server port cannot be 0");
        }
        
        if self.runner.memory_limit_mb == 0 {
            anyhow::bail!("Memory limit cannot be 0");
        }
        
        if self.runner.execution_timeout_seconds == 0 {
            anyhow::bail!("Execution timeout cannot be 0");
        }
        
        if !["Speed", "SpeedAndSize", "None"].contains(&self.runner.cranelift_optimization.as_str()) {
            anyhow::bail!("Invalid cranelift optimization level: {}", self.runner.cranelift_optimization);
        }
        
        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            server: default_server(),
            runner: default_runner(),
            rungroups: vec![],
            metrics: default_metrics(),
        }
    }
}

fn default_server() -> ServerConfig {
    ServerConfig {
        host: default_host(),
        port: default_port(),
        repository_path: default_repository_path(),
    }
}

fn default_runner() -> RunnerConfig {
    RunnerConfig {
        memory_limit_mb: default_memory_limit_mb(),
        execution_timeout_seconds: default_execution_timeout_seconds(),
        cranelift_optimization: default_cranelift_optimization(),
        enable_caching: default_enable_caching(),
        runtimes: default_runtimes_path(),
    }
}

fn default_metrics() -> MetricsConfig {
    MetricsConfig {
        enable: default_metrics_enable(),
    }
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    3030
}

fn default_repository_path() -> PathBuf {
    PathBuf::from("./repository")
}

fn default_memory_limit_mb() -> usize {
    100
}

fn default_execution_timeout_seconds() -> u64 {
    300
}

fn default_cranelift_optimization() -> String {
    "Speed".to_string()
}

fn default_enable_caching() -> bool {
    true
}

fn default_runtimes_path() -> PathBuf {
    PathBuf::from("./unic0rn_server/runtimes")
}

fn default_metrics_enable() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.server.port, 3030);
        assert_eq!(config.server.host, "0.0.0.0");
        assert_eq!(config.runner.memory_limit_mb, 100);
    }
    
    #[test]
    fn test_config_validation() {
        let mut config = Config::default();
        assert!(config.validate().is_ok());
        
        config.server.port = 0;
        assert!(config.validate().is_err());
    }
}