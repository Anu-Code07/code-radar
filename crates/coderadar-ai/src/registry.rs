use crate::provider::AiProvider;
use crate::providers::{GroqProvider, OllamaProvider, OpenRouterProvider};
use coderadar_config::AiConfig;
use coderadar_core::CodeRadarError;
use std::collections::HashMap;
use std::sync::Arc;

/// Registry of available AI providers.
pub struct AiProviderRegistry {
    providers: HashMap<String, Arc<dyn AiProvider>>,
}

impl AiProviderRegistry {
    pub fn from_config(config: &AiConfig) -> Result<Self, CodeRadarError> {
        let mut registry = Self {
            providers: HashMap::new(),
        };

        registry.register(Arc::new(OllamaProvider::new(config)));

        if let Ok(groq) = GroqProvider::new(config) {
            registry.register(Arc::new(groq));
        }

        if let Ok(openrouter) = OpenRouterProvider::new(config) {
            registry.register(Arc::new(openrouter));
        }

        Ok(registry)
    }

    pub fn register(&mut self, provider: Arc<dyn AiProvider>) {
        self.providers.insert(provider.name().to_string(), provider);
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn AiProvider>> {
        self.providers.get(name).cloned()
    }

    pub fn default_provider(&self, config: &AiConfig) -> Option<Arc<dyn AiProvider>> {
        self.get(&config.provider)
            .or_else(|| self.providers.values().next().cloned())
    }

    pub fn provider_names(&self) -> Vec<String> {
        self.providers.keys().cloned().collect()
    }
}
