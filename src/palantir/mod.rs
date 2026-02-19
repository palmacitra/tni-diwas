// palantir/mod.rs — Palantir Foundry + AIP Integration
// Bidirectional sync of TNI-DIWAS tracks and ontology objects
// with Palantir Foundry via Foundry Data Connection + AIP Agent API

use anyhow::Result;
use serde::{Deserialize, Serialize};
use reqwest::Client;
use std::time::Duration;

pub mod foundry_client;
pub mod ontology_sync;
pub mod aip_agent;

const FOUNDRY_API_VERSION: &str = "v1";

/// Configuration for the Palantir Foundry connection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoundryConfig {
    pub base_url:      String,       // https://tni-diwas.palantirfoundry.com
    pub client_id:     String,
    pub token_endpoint: String,
    pub dataset_rid:   String,       // Foundry dataset resource identifier
    pub ontology_rid:  String,
    pub aip_agent_rid: String,
}

/// Palantir Foundry client wrapper.
pub struct FoundryClient {
    pub config:    FoundryConfig,
    pub http:      Client,
    pub token:     Option<String>,
}

impl FoundryClient {
    pub fn new(config: FoundryConfig) -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(30))
            .https_only(true)
            .build()?;
        Ok(Self { config, http, token: None })
    }

    /// Authenticate via OAuth2 client credentials flow.
    pub async fn authenticate(&mut self) -> Result<()> {
        let resp = self.http
            .post(&self.config.token_endpoint)
            .form(&[
                ("grant_type",    "client_credentials"),
                ("client_id",     &self.config.client_id),
                ("scope",         "foundry:datasets:read foundry:datasets:write foundry:ontologies:read"),
            ])
            .send()
            .await?
            .json::<TokenResponse>()
            .await?;
        self.token = Some(resp.access_token);
        Ok(())
    }

    /// Push a batch of fused tracks to the Foundry dataset.
    pub async fn push_tracks(&self, tracks: &[super::fusion::FusedTrack]) -> Result<()> {
        let token = self.token.as_ref().ok_or_else(|| anyhow::anyhow!("Not authenticated"))?;
        let url = format!(
            "{}/api/datasets/{}/transactions",
            self.config.base_url, self.config.dataset_rid
        );
        self.http
            .post(&url)
            .bearer_auth(token)
            .json(&TransactionPayload {
                transaction_type: "APPEND".into(),
                records: tracks.iter().map(|t| serde_json::to_value(t).unwrap()).collect(),
            })
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    /// Query the AIP agent for threat assessment narrative.
    pub async fn query_aip_agent(&self, context: &str) -> Result<String> {
        let token = self.token.as_ref().ok_or_else(|| anyhow::anyhow!("Not authenticated"))?;
        let url = format!(
            "{}/api/aip-agents/{}/messages",
            self.config.base_url, self.config.aip_agent_rid
        );
        let resp = self.http
            .post(&url)
            .bearer_auth(token)
            .json(&AIPRequest {
                inputs: vec![AIPMessage { role: "user".into(), content: context.into() }],
            })
            .send()
            .await?
            .json::<AIPResponse>()
            .await?;
        Ok(resp.output.content)
    }
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[allow(dead_code)]
    expires_in: u64,
}

#[derive(Debug, Serialize)]
struct TransactionPayload {
    transaction_type: String,
    records: Vec<serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct AIPRequest {
    inputs: Vec<AIPMessage>,
}

#[derive(Debug, Serialize, Deserialize)]
struct AIPMessage {
    role:    String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct AIPResponse {
    output: AIPMessage,
}

/// Ontology object types mirroring Palantir Foundry schema.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoundryTrackObject {
    pub primary_key:    String,
    pub object_type:    String,
    pub lat:            f64,
    pub lon:            f64,
    pub threat_level:   String,
    pub last_updated:   String,
    pub sensor_sources: Vec<String>,
    pub classification: String,
}
