// ar/mod.rs — Augmented Reality Overlay Pipeline
// Drives WebXR / HoloLens 2 / Android AR overlays from fused track data
// Output: AROverlayFrame pushed via WebSocket to field devices

use anyhow::Result;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub mod webxr;
pub mod hololens;
pub mod projection;
pub mod symbology;

/// An AR overlay frame — sent to AR headsets / mobile devices at up to 60Hz.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AROverlayFrame {
    pub frame_id:    Uuid,
    pub timestamp:   DateTime<Utc>,
    pub operator_id: String,
    pub position:    ARPosition,
    pub entities:    Vec<AREntity>,
    pub alerts:      Vec<ARAlert>,
    pub grid_lines:  bool,
    pub classification_banner: String,
}

/// The operator's current position and orientation in the world.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ARPosition {
    pub lat:         f64,
    pub lon:         f64,
    pub altitude_m:  f32,
    pub heading_deg: f32,
    pub pitch_deg:   f32,
    pub roll_deg:    f32,
}

/// A single annotated entity rendered in the AR view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AREntity {
    pub track_id:    String,
    pub symbol:      MILSymbol,       // MIL-STD-2525D symbology code
    pub lat:         f64,
    pub lon:         f64,
    pub altitude_m:  Option<f32>,
    pub label:       String,
    pub threat_color: ThreatColor,
    pub range_m:     f32,
    pub bearing_deg: f32,
    pub velocity_vector: Option<[f32; 3]>,
    pub age_seconds: f32,
}

/// MIL-STD-2525D symbol code.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MILSymbol {
    pub sidc:        String,          // Symbol Identification Code — 20 chars
    pub modifier_c:  Option<String>,  // Quantity
    pub modifier_t:  Option<String>,  // Unique designation
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ThreatColor {
    Blue,    // Friend
    Red,     // Hostile
    Yellow,  // Suspected
    Green,   // Neutral
    White,   // Unknown
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ARAlert {
    pub id:        Uuid,
    pub severity:  AlertSeverity,
    pub message:   String,
    pub position:  Option<[f64; 2]>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertSeverity { Info, Warning, Critical }

/// Builds an AR overlay frame for a specific operator from the tactical picture.
pub struct ARFrameBuilder {
    pub max_entity_range_m: f32,
    pub symbology_standard: SymbologyStandard,
}

#[derive(Debug, Clone)]
pub enum SymbologyStandard {
    MilStd2525D,
    APP6D,
}

impl ARFrameBuilder {
    pub fn new(max_range_m: f32) -> Self {
        Self {
            max_entity_range_m: max_range_m,
            symbology_standard: SymbologyStandard::MilStd2525D,
        }
    }

    pub fn build(
        &self,
        operator_pos: ARPosition,
        tracks: &[super::fusion::FusedTrack],
        operator_id: &str,
    ) -> AROverlayFrame {
        let entities: Vec<AREntity> = tracks
            .iter()
            .filter_map(|t| self.track_to_entity(t, &operator_pos))
            .collect();

        AROverlayFrame {
            frame_id: Uuid::new_v4(),
            timestamp: Utc::now(),
            operator_id: operator_id.to_string(),
            position: operator_pos,
            entities,
            alerts: vec![],
            grid_lines: true,
            classification_banner: "RAHASIA".to_string(),
        }
    }

    fn track_to_entity(
        &self,
        track: &super::fusion::FusedTrack,
        op: &ARPosition,
    ) -> Option<AREntity> {
        let range = haversine_m(op.lat, op.lon, track.position.lat, track.position.lon);
        if range > self.max_entity_range_m { return None; }

        let bearing = bearing_deg(op.lat, op.lon, track.position.lat, track.position.lon);
        let threat_color = match track.iff_status {
            super::fusion::IFFStatus::Friend  => ThreatColor::Blue,
            super::fusion::IFFStatus::Foe     => ThreatColor::Red,
            super::fusion::IFFStatus::Neutral => ThreatColor::Green,
            _                                 => ThreatColor::White,
        };

        Some(AREntity {
            track_id:    track.track_id.clone(),
            symbol:      MILSymbol { sidc: "10033000001211000000".into(), modifier_c: None, modifier_t: None },
            lat:         track.position.lat,
            lon:         track.position.lon,
            altitude_m:  track.altitude_m,
            label:       track.entity_class.clone(),
            threat_color,
            range_m:     range,
            bearing_deg: bearing,
            velocity_vector: None,
            age_seconds: 0.0,
        })
    }
}

fn haversine_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f32 {
    const R: f64 = 6_371_000.0;
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
          + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlon / 2.0).sin().powi(2);
    (R * 2.0 * a.sqrt().atan2((1.0 - a).sqrt())) as f32
}

fn bearing_deg(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f32 {
    let dlon = (lon2 - lon1).to_radians();
    let y = dlon.sin() * lat2.to_radians().cos();
    let x = lat1.to_radians().cos() * lat2.to_radians().sin()
          - lat1.to_radians().sin() * lat2.to_radians().cos() * dlon.cos();
    (y.atan2(x).to_degrees() + 360.0) as f32 % 360.0
}
