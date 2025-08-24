use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunGroup {
    pub name: String,
    pub max_parallel: Option<usize>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunGroupConfig {
    pub default: String,
    pub groups: Vec<RunGroup>,
}

impl Default for RunGroupConfig {
    fn default() -> Self {
        Self {
            default: "~SYS".to_string(),
            groups: vec![
                RunGroup {
                    name: "~SYS".to_string(),
                    max_parallel: None,
                    description: "System - unlimited parallel execution".to_string(),
                },
                RunGroup {
                    name: "~STAIRS".to_string(),
                    max_parallel: Some(1),
                    description: "Sequential - kills running app when starting new".to_string(),
                },
                RunGroup {
                    name: "~DISPLAY".to_string(),
                    max_parallel: Some(1),
                    description: "Display - only one UI app at a time".to_string(),
                },
            ],
        }
    }
}

pub struct RunGroupManager {
    config: RunGroupConfig,
    active_apps: Arc<RwLock<HashMap<String, HashSet<Uuid>>>>, // group -> running apps
}

impl RunGroupManager {
    pub fn new(config: RunGroupConfig) -> Self {
        let mut active_apps = HashMap::new();
        
        // Initialize empty sets for each group
        for group in &config.groups {
            active_apps.insert(group.name.clone(), HashSet::new());
        }
        
        Self {
            config,
            active_apps: Arc::new(RwLock::new(active_apps)),
        }
    }
    
    pub fn from_config(groups: &[crate::config::RunGroupConfig]) -> Self {
        let config_groups = groups.iter().map(|g| RunGroup {
            name: g.name.clone(),
            max_parallel: g.max_proc,
            description: g.max_proc
                .map(|n| format!("Max {} parallel", n))
                .unwrap_or_else(|| "Unlimited parallel execution".to_string()),
        }).collect();
        
        let config = RunGroupConfig {
            default: "~SYS".to_string(),
            groups: config_groups,
        };
        
        Self::new(config)
    }
    
    pub fn from_config_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let toml_value: toml::Value = toml::from_str(&content)?;
        
        // Extract just the rungroups section
        let config = if let Some(rungroups) = toml_value.get("rungroups") {
            let config: RunGroupConfig = rungroups.clone().try_into()?;
            config
        } else {
            warn!("No rungroups config found, using defaults");
            RunGroupConfig::default()
        };
        
        Ok(Self::new(config))
    }
    
    pub fn default() -> Self {
        Self::new(RunGroupConfig::default())
    }
    
    /// Check if we need to kill an app before starting a new one in the group
    pub async fn get_app_to_kill(&self, group: &str) -> Option<Uuid> {
        let active = self.active_apps.read().await;
        
        // Find the group config
        let group_config = self.config.groups.iter()
            .find(|g| g.name == group)?;
        
        // If unlimited, no need to kill
        let max_parallel = group_config.max_parallel?;
        
        // Get running apps in this group
        let running_apps = active.get(group)?;
        
        // If at limit, return the first app to kill
        if running_apps.len() >= max_parallel {
            running_apps.iter().next().copied()
        } else {
            None
        }
    }
    
    /// Register an app as running in a group
    pub async fn register_running(&self, uuid: Uuid, group: &str) {
        let mut active = self.active_apps.write().await;
        
        // Remove from any existing group
        for (_group_name, apps) in active.iter_mut() {
            apps.remove(&uuid);
        }
        
        // Add to new group
        if let Some(apps) = active.get_mut(group) {
            apps.insert(uuid);
            info!("🏃 App {} now running in group {}", uuid, group);
        } else {
            warn!("Unknown group: {}, defaulting to ~SYS", group);
            if let Some(sys_apps) = active.get_mut("~SYS") {
                sys_apps.insert(uuid);
            }
        }
    }
    
    /// Unregister an app when it stops
    pub async fn unregister(&self, uuid: Uuid) {
        let mut active = self.active_apps.write().await;
        
        for (_group_name, apps) in active.iter_mut() {
            if apps.remove(&uuid) {
                info!("🛑 App {} unregistered from rungroup", uuid);
                break;
            }
        }
    }
    
    /// Get list of all groups with their running counts
    pub async fn get_group_info(&self) -> Vec<unic0rn_data::RunGroupInfo> {
        let active = self.active_apps.read().await;
        
        self.config.groups.iter().map(|group| {
            let running_count = active.get(&group.name)
                .map(|apps| apps.len())
                .unwrap_or(0);
            
            unic0rn_data::RunGroupInfo {
                name: group.name.clone(),
                max_parallel: group.max_parallel,
                description: group.description.clone(),
                running_count,
            }
        }).collect()
    }
    
    /// Get running count for a specific group
    pub async fn get_group_count(&self, group: &str) -> (usize, Option<usize>) {
        let active = self.active_apps.read().await;
        
        let running = active.get(group)
            .map(|apps| apps.len())
            .unwrap_or(0);
        
        let max = self.config.groups.iter()
            .find(|g| g.name == group)
            .and_then(|g| g.max_parallel);
        
        (running, max)
    }
}