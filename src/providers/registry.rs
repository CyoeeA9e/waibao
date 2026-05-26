use crate::providers::base::Provider;
use std::collections::HashMap;
use std::sync::Arc;

pub struct ProviderRegistry {
    providers: HashMap<String, Arc<dyn Provider>>,
    #[allow(dead_code)]
    default: String,
}

impl ProviderRegistry {
    pub fn new(default_name: impl Into<String>, provider: Box<dyn Provider>) -> Self {
        let mut providers = HashMap::new();
        let name = default_name.into();
        providers.insert(name.clone(), Arc::from(provider));
        Self {
            providers,
            default: name,
        }
    }

    #[allow(dead_code)]
    pub fn register(&mut self, name: impl Into<String>, provider: Box<dyn Provider>) {
        self.providers.insert(name.into(), Arc::from(provider));
    }

    #[allow(dead_code)]
    pub fn get(&self, name: &str) -> Option<Arc<dyn Provider>> {
        self.providers.get(name).cloned()
    }

    pub fn default(&self) -> Arc<dyn Provider> {
        self.providers.get(&self.default).unwrap().clone()
    }
}
