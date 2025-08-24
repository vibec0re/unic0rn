use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::task::JoinHandle;
use uuid::Uuid;

pub struct SubscriptionManager {
    pub output_subscriptions: Arc<RwLock<HashSet<Uuid>>>,
    pub metrics_subscriptions: Arc<RwLock<HashSet<Uuid>>>,
    pub output_tasks: Vec<JoinHandle<()>>,
    pub metrics_tasks: Vec<JoinHandle<()>>,
}

impl SubscriptionManager {
    pub fn new() -> Self {
        Self {
            output_subscriptions: Arc::new(RwLock::new(HashSet::new())),
            metrics_subscriptions: Arc::new(RwLock::new(HashSet::new())),
            output_tasks: Vec::new(),
            metrics_tasks: Vec::new(),
        }
    }
    
    pub async fn subscribe_output(&mut self, uuid: Uuid) -> bool {
        self.output_subscriptions.write().await.insert(uuid)
    }
    
    pub async fn unsubscribe_output(&mut self, uuid: &Uuid) -> bool {
        self.output_subscriptions.write().await.remove(uuid)
    }
    
    pub async fn subscribe_metrics(&mut self, uuid: Uuid) -> bool {
        self.metrics_subscriptions.write().await.insert(uuid)
    }
    
    pub async fn unsubscribe_metrics(&mut self, uuid: &Uuid) -> bool {
        self.metrics_subscriptions.write().await.remove(uuid)
    }
    
    pub async fn is_subscribed_output(&self, uuid: &Uuid) -> bool {
        self.output_subscriptions.read().await.contains(uuid)
    }
    
    pub async fn is_subscribed_metrics(&self, uuid: &Uuid) -> bool {
        self.metrics_subscriptions.read().await.contains(uuid)
    }
    
    pub fn add_output_task(&mut self, task: JoinHandle<()>) {
        self.output_tasks.push(task);
    }
    
    pub fn add_metrics_task(&mut self, task: JoinHandle<()>) {
        self.metrics_tasks.push(task);
    }
    
    pub async fn clear(&mut self) {
        // Abort all tasks
        for task in self.output_tasks.drain(..) {
            task.abort();
        }
        for task in self.metrics_tasks.drain(..) {
            task.abort();
        }
        
        // Clear subscriptions
        self.output_subscriptions.write().await.clear();
        self.metrics_subscriptions.write().await.clear();
    }
}