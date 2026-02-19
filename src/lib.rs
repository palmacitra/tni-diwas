// tni-diwas: Digital Imaging Warfare & Awareness System
// Tentara Nasional Indonesia — Digital Systems Command
// Revision 1.0 — CLASSIFIED PROTOTYPE

pub mod api;
pub mod ar;
pub mod imaging;
pub mod fusion;
pub mod palantir;
pub mod sentinel;
pub mod crypto;
pub mod telemetry;

use anyhow::Result;
use tracing::info;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const SYSTEM_ID: &str = "TNI-DIWAS-CORE";

/// Top-level system context shared across all subsystems.
#[derive(Clone, Debug)]
pub struct DiwasContext {
    pub system_id:     String,
    pub classification: ClassificationLevel,
    pub region:        OperationalRegion,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum ClassificationLevel {
    Unclassified,
    Restricted,
    Confidential,
    Secret,
    TopSecret,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum OperationalRegion {
    KodamI,   // Bukit Barisan — Sumatra
    KodamII,  // Sriwijaya
    KodamIII, // Siliwangi — West Java
    KodamIV,  // Diponegoro — Central Java
    KodamV,   // Brawijaya — East Java
    KodamXVII,// Cenderawasih — Papua
    Maritime,
    Airspace,
    Cyber,
}

impl DiwasContext {
    pub fn new(region: OperationalRegion, level: ClassificationLevel) -> Self {
        Self {
            system_id: format!("{}-{}", SYSTEM_ID, uuid::Uuid::new_v4()),
            classification: level,
            region,
        }
    }
}

pub async fn init_system(ctx: &DiwasContext) -> Result<()> {
    info!(
        system_id = %ctx.system_id,
        "TNI-DIWAS v{} initializing",
        VERSION
    );
    Ok(())
}
