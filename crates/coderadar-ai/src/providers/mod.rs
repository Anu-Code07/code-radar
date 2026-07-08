use crate::provider::{AiAnalysisRequest, AiAnalysisResponse, AiProvider, AiReviewRequest};
use crate::response::{parse_ai_response, parse_review_response};
use async_trait::async_trait;
use coderadar_config::AiConfig;
use coderadar_core::{CodeRadarError, Issue, ReviewResult};
use reqwest::Client;
use std::time::Duration;
use tracing::debug;

/// Ollama local LLM provider.
pub struct OllamaProvider {
    client: Client,
    base_url: String,
    model: String,
}

impl OllamaProvider {
    pub fn new(config: &AiConfig) -> Self {
        let base_url = if config.base_url.is_empty() {
            "http://localhost:11434".to_string()
        } else {
            config.base_url.clone()
        };

        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .unwrap_or_default();

        Self {
            client,
            base_url,
            model: config.model.clone(),
        }
    }

    async fn chat(&self, prompt: &str) -> Result<String, CodeRadarError> {
        let url = format!("{}/api/generate", self.base_url);
        let body = serde_json::json!({
            "model": self.model,
            "prompt": prompt,
            "stream": false
        });

        let response = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| CodeRadarError::AiProvider(format!("Ollama request failed: {e}")))?;

        if !response.status().is_success() {
            return Err(CodeRadarError::AiProvider(format!(
                "Ollama returned status {}",
                response.status()
            )));
        }

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| CodeRadarError::AiProvider(format!("Ollama response parse failed: {e}")))?;

        json.get("response")
            .and_then(|r| r.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| CodeRadarError::AiProvider("Ollama response missing 'response' field".to_string()))
    }
}

#[async_trait]
impl AiProvider for OllamaProvider {
    fn name(&self) -> &str {
        "ollama"
    }

    async fn health_check(&self) -> Result<bool, CodeRadarError> {
        let url = format!("{}/api/tags", self.base_url);
        match self.client.get(&url).send().await {
            Ok(resp) => Ok(resp.status().is_success()),
            Err(_) => Ok(false),
        }
    }

    async fn analyze(&self, request: &AiAnalysisRequest) -> Result<AiAnalysisResponse, CodeRadarError> {
        let prompt = format!(
            "You are a principal software engineer performing static code analysis.\n\
             Analyze the following {} code from {} and identify issues.\n\
             Return JSON with fields: issues (array of {{title, message, severity, rule_id}}), \
             summary, confidence (0-1), refactoring_suggestion.\n\n\
             Code:\n```\n{}\n```",
            request.language, request.file_path, request.code
        );

        let response = self.chat(&prompt).await?;
        debug!(provider = "ollama", "received analysis response");

        Ok(parse_ai_response(&response))
    }

    async fn review(&self, request: &AiReviewRequest) -> Result<ReviewResult, CodeRadarError> {
        let role = format!("{:?}", request.role);
        let prompt = format!(
            "You are a {role} reviewing a code change.\n\
             Analyze this diff and provide blocking issues, non-blocking issues, and suggestions.\n\
             Return JSON with fields: blocking_issues, non_blocking_issues, suggestions, summary, confidence.\n\n\
             Diff:\n```\n{}\n```",
            request.diff
        );

        let response = self.chat(&prompt).await?;
        Ok(parse_review_response(&response))
    }

    async fn explain_issue(&self, issue: &Issue, code: &str) -> Result<String, CodeRadarError> {
        let prompt = format!(
            "Explain this code issue to a developer:\n\
             Title: {}\nMessage: {}\nRule: {}\n\
             Code:\n```\n{}\n```\n\
             Provide a clear explanation and fix.",
            issue.title, issue.message, issue.rule_id, code
        );
        self.chat(&prompt).await
    }

    async fn generate_refactor(
        &self,
        code: &str,
        language: &str,
        goal: &str,
    ) -> Result<String, CodeRadarError> {
        let prompt = format!(
            "Refactor this {language} code to achieve: {goal}\n\
             Return only the refactored code.\n\n\
             Original:\n```\n{code}\n```"
        );
        self.chat(&prompt).await
    }

    async fn complete(&self, prompt: &str) -> Result<String, CodeRadarError> {
        self.chat(prompt).await
    }
}

/// Groq cloud LLM provider.
pub struct GroqProvider {
    client: Client,
    api_key: String,
    model: String,
}

impl GroqProvider {
    pub fn new(config: &AiConfig) -> Result<Self, CodeRadarError> {
        let api_key = std::env::var(&config.api_key_env).map_err(|_| {
            CodeRadarError::AiProvider(format!(
                "API key not found in environment variable {}",
                config.api_key_env
            ))
        })?;

        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .map_err(|e| CodeRadarError::AiProvider(e.to_string()))?;

        Ok(Self {
            client,
            api_key,
            model: config.model.clone(),
        })
    }

    async fn chat(&self, prompt: &str) -> Result<String, CodeRadarError> {
        let url = "https://api.groq.com/openai/v1/chat/completions";
        let body = serde_json::json!({
            "model": self.model,
            "messages": [{"role": "user", "content": prompt}],
            "temperature": 0.1
        });

        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| CodeRadarError::AiProvider(format!("Groq request failed: {e}")))?;

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| CodeRadarError::AiProvider(e.to_string()))?;

        json.pointer("/choices/0/message/content")
            .and_then(|c| c.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| CodeRadarError::AiProvider("Groq response missing content".to_string()))
    }
}

#[async_trait]
impl AiProvider for GroqProvider {
    fn name(&self) -> &str {
        "groq"
    }

    async fn health_check(&self) -> Result<bool, CodeRadarError> {
        Ok(!self.api_key.is_empty())
    }

    async fn analyze(&self, request: &AiAnalysisRequest) -> Result<AiAnalysisResponse, CodeRadarError> {
        let prompt = format!(
            "Analyze this {} code and return JSON with issues, summary, confidence:\n{}",
            request.language, request.code
        );
        let response = self.chat(&prompt).await?;
        Ok(parse_ai_response(&response))
    }

    async fn review(&self, request: &AiReviewRequest) -> Result<ReviewResult, CodeRadarError> {
        let role = format!("{:?}", request.role);
        let rules_context = request
            .context
            .as_deref()
            .map(|c| format!("\n\nTeam rules:\n{c}"))
            .unwrap_or_default();
        let prompt = format!(
            "You are a {role} reviewing a code change.\n\
             Return JSON: blocking_issues, non_blocking_issues, suggestions, summary, confidence.\n\
             Each issue: title, message, severity, rule_id, file_path, line, suggestion.{rules_context}\n\n\
             Diff:\n```\n{}\n```",
            request.diff
        );
        let response = self.chat(&prompt).await?;
        Ok(parse_review_response(&response))
    }

    async fn explain_issue(&self, issue: &Issue, code: &str) -> Result<String, CodeRadarError> {
        let prompt = format!("Explain: {} - {}\nCode:\n{}", issue.title, issue.message, code);
        self.chat(&prompt).await
    }

    async fn generate_refactor(
        &self,
        code: &str,
        language: &str,
        goal: &str,
    ) -> Result<String, CodeRadarError> {
        let prompt = format!("Refactor this {language} code ({goal}):\n{code}");
        self.chat(&prompt).await
    }

    async fn complete(&self, prompt: &str) -> Result<String, CodeRadarError> {
        self.chat(prompt).await
    }
}

/// OpenRouter multi-model provider.
pub struct OpenRouterProvider {
    #[allow(dead_code)]
    client: Client,
    api_key: String,
    model: String,
}

impl OpenRouterProvider {
    pub fn new(config: &AiConfig) -> Result<Self, CodeRadarError> {
        let api_key = std::env::var(&config.api_key_env).map_err(|_| {
            CodeRadarError::AiProvider(format!("API key not found: {}", config.api_key_env))
        })?;

        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .map_err(|e| CodeRadarError::AiProvider(e.to_string()))?;

        Ok(Self {
            client,
            api_key,
            model: config.model.clone(),
        })
    }
}

#[async_trait]
impl AiProvider for OpenRouterProvider {
    fn name(&self) -> &str {
        "openrouter"
    }

    async fn health_check(&self) -> Result<bool, CodeRadarError> {
        Ok(!self.api_key.is_empty())
    }

    async fn analyze(&self, request: &AiAnalysisRequest) -> Result<AiAnalysisResponse, CodeRadarError> {
        let client = Client::new();
        let body = serde_json::json!({
            "model": self.model,
            "messages": [{"role": "user", "content": format!("Analyze:\n{}", request.code)}]
        });

        let response = client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| CodeRadarError::AiProvider(e.to_string()))?;

        let json: serde_json::Value = response.json().await.map_err(|e| CodeRadarError::AiProvider(e.to_string()))?;
        let content = json
            .pointer("/choices/0/message/content")
            .and_then(|c| c.as_str())
            .unwrap_or("");

        Ok(parse_ai_response(content))
    }

    async fn review(&self, request: &AiReviewRequest) -> Result<ReviewResult, CodeRadarError> {
        let role = format!("{:?}", request.role);
        let rules_context = request
            .context
            .as_deref()
            .map(|c| format!("\n\nTeam rules:\n{c}"))
            .unwrap_or_default();
        let prompt = format!(
            "You are a {role} reviewing a code change.\n\
             Return JSON: blocking_issues, non_blocking_issues, suggestions, summary, confidence.\n{rules_context}\n\n\
             Diff:\n```\n{}\n```",
            request.diff
        );
        let response = self.complete(&prompt).await?;
        Ok(parse_review_response(&response))
    }

    async fn explain_issue(&self, issue: &Issue, _code: &str) -> Result<String, CodeRadarError> {
        Ok(format!("{}: {}", issue.title, issue.message))
    }

    async fn generate_refactor(
        &self,
        code: &str,
        language: &str,
        goal: &str,
    ) -> Result<String, CodeRadarError> {
        let prompt = format!("Refactor this {language} code ({goal}):\n{code}");
        self.complete(&prompt).await
    }

    async fn complete(&self, prompt: &str) -> Result<String, CodeRadarError> {
        let client = Client::new();
        let body = serde_json::json!({
            "model": self.model,
            "messages": [{"role": "user", "content": prompt}]
        });

        let response = client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| CodeRadarError::AiProvider(e.to_string()))?;

        let json: serde_json::Value = response.json().await.map_err(|e| CodeRadarError::AiProvider(e.to_string()))?;
        json.pointer("/choices/0/message/content")
            .and_then(|c| c.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| CodeRadarError::AiProvider("OpenRouter response missing content".into()))
    }
}
