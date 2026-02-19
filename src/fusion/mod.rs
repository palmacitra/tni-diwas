// fusion/mod.rs — Multi-Source ISR Sensor Fusion Engine
// Fuses SAR + EO/IR + SIGINT + AIS + radar tracks into a unified tactical picture

use anyhow::Result;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;

pub mod tracker;
pub mod correlator;
pub mod kalman;
pub mod threat_assessment;

/// A fused track — the canonical representation of a tracked entity
/// across all sensor modalities.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FusedTrack {
    pub track_id:      String,
    pub entity_class:  String,
    pub position:      GeoPoint,
    pub velocity:      Option<Velocity>,
    pub heading_deg:   Option<f32>,
    pub altitude_m:    Option<f32>,
    pub confidence:    f32,
    pub threat_level:  ThreatLevel,
    pub contributing_sensors: Vec<String>,
    pub first_seen:    DateTime<Utc>,
    pub last_updated:  DateTime<Utc>,
    pub iff_status:    IFFStatus,
    pub attributes:    serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoPoint {
    pub lat:  f64,
    pub lon:  f64,
    pub alt_m: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Velocity {
    pub speed_knots: f32,
    pub course_deg:  f32,
    pub vertical_fpm: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThreatLevel {
    Unknown   = 0,
    Neutral   = 1,
    Suspected = 2,
    Hostile   = 3,
    Critical  = 4,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IFFStatus {
    Friend,
    Foe,
    Neutral,
    Unknown,
    Pending,
}

/// The live tactical picture — thread-safe, shared across all API handlers.
pub struct TacticalPicture {
    pub tracks:       Arc<DashMap<String, FusedTrack>>,
    pub update_tx:    broadcast::Sender<TrackUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackUpdate {
    pub kind:  UpdateKind,
    pub track: FusedTrack,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UpdateKind { New, Updated, Dropped }

impl TacticalPicture {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(4096);
        Self {
            tracks: Arc::new(DashMap::new()),
            update_tx: tx,
        }
    }

    pub fn upsert(&self, track: FusedTrack) -> Result<()> {
        let kind = if self.tracks.contains_key(&track.track_id) {
            UpdateKind::Updated
        } else {
            UpdateKind::New
        };
        let update = TrackUpdate { kind, track: track.clone() };
        self.tracks.insert(track.track_id.clone(), track);
        let _ = self.update_tx.send(update);
        Ok(())
    }

    pub fn get_hostile_tracks(&self) -> Vec<FusedTrack> {
        self.tracks
            .iter()
            .filter(|t| t.threat_level >= ThreatLevel::Suspected)
            .map(|t| t.clone())
            .collect()
    }
}

/// Sensor data ingestion — accepts raw reports from heterogeneous sources.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SensorReport {
    AIS    { mmsi: u32, lat: f64, lon: f64, speed: f32, course: f32, vessel_name: String },
    Radar  { track_id: String, range_nm: f32, bearing_deg: f32, elevation_deg: Option<f32> },
    EOIR   { detection_id: Uuid, class: String, confidence: f32, lat: f64, lon: f64 },
    SIGINT { emitter_id: String, freq_hz: f64, lat: f64, lon: f64, power_dbm: f32 },
    HUMINT { report_id: Uuid, narrative: String, location: GeoPoint, reliability: char },
    UAV    { platform_id: String, lat: f64, lon: f64, altitude_m: f32, payload_json: serde_json::Value },
}

/// Fusion engine — correlates reports across sources and updates the tactical picture.
pub struct FusionEngine {
    pub picture: Arc<TacticalPicture>,
}

impl FusionEngine {
    pub fn new(picture: Arc<TacticalPicture>) -> Self {
        Self { picture }
    }

    pub async fn ingest(&self, report: SensorReport) -> Result<()> {
        let track = self.correlate_and_fuse(report).await?;
        self.picture.upsert(track)?;
        Ok(())
    }

    async fn correlate_and_fuse(&self, report: SensorReport) -> Result<FusedTrack> {
        // Real implementation: Kalman filter + Hungarian algorithm correlation
        // This stub returns a synthesized track for each report type
        let now = Utc::now();
        match report {
            SensorReport::AIS { mmsi, lat, lon, speed, course, vessel_name } => {
                Ok(FusedTrack {
                    track_id: format!("AIS-{}", mmsi),
                    entity_class: "SurfaceVessel".into(),
                    position: GeoPoint { lat, lon, alt_m: None },
                    velocity: Some(Velocity { speed_knots: speed, course_deg: course, vertical_fpm: None }),
                    heading_deg: Some(course),
                    altitude_m: None,
                    confidence: 0.99,
                    threat_level: ThreatLevel::Unknown,
                    contributing_sensors: vec!["AIS".into()],
                    first_seen: now,
                    last_updated: now,
                    iff_status: IFFStatus::Unknown,
                    attributes: serde_json::json!({ "vessel_name": vessel_name, "mmsi": mmsi }),
                })
            }
            _ => Err(anyhow::anyhow!("Unhandled report type in stub")),
        }
    }
}
