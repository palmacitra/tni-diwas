// imaging/mod.rs — Digital Imaging Pipeline
// SAR, EO/IR, hyperspectral, and multispectral sensor fusion

use anyhow::Result;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub mod sar;
pub mod eoir;
pub mod hyperspectral;
pub mod change_detection;
pub mod object_detection;
pub mod geo_registration;

/// A raw imaging frame from any sensor modality.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImagingFrame {
    pub id:            Uuid,
    pub sensor_id:     String,
    pub modality:      SensorModality,
    pub timestamp:     DateTime<Utc>,
    pub lat:           f64,
    pub lon:           f64,
    pub altitude_m:    f32,
    pub resolution_m:  f32,         // Ground sampling distance in meters
    pub classification: String,
    pub payload:       Vec<u8>,     // Raw bytes — JPEG2000 / GeoTIFF / HDF5
    pub metadata:      FrameMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SensorModality {
    /// Synthetic Aperture Radar — all-weather, day/night
    SAR { band: RadarBand, polarization: Polarization },
    /// Electro-Optical / Infrared
    EOIR { spectrum: EoirSpectrum },
    /// Hyperspectral — 400–2500nm, 256+ bands
    Hyperspectral { band_count: u16 },
    /// Full Motion Video — UAV feeds
    FMV { frame_rate: u8, codec: String },
    /// Signals Intelligence overlay
    SIGINT { frequency_hz: f64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RadarBand { X, C, L, P, Ku }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Polarization { HH, VV, HV, VH, Quad }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EoirSpectrum {
    Visible,           // 400–700nm
    NearInfrared,      // 700–1000nm
    ShortWaveIR,       // 1000–2500nm
    MidWaveIR,         // 3–5 um
    LongWaveIR,        // 8–12 um (thermal)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameMetadata {
    pub platform:      String,       // "CN-235", "UAV-MALE", "Satelit-LAPAN"
    pub look_angle_deg: f32,
    pub sun_elevation_deg: f32,
    pub cloud_cover_pct: u8,
    pub gsd_m:         f32,
    pub epsg:          u32,          // Coordinate reference system
}

/// The result of running the full imaging pipeline on a frame.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessedScene {
    pub id:           Uuid,
    pub source_frame: Uuid,
    pub detections:   Vec<Detection>,
    pub change_mask:  Option<Vec<u8>>,
    pub geo_json:     String,
    pub processed_at: DateTime<Utc>,
    pub confidence:   f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Detection {
    pub id:            Uuid,
    pub class:         TargetClass,
    pub confidence:    f32,
    pub bbox_px:       [u32; 4],     // [x, y, w, h]
    pub geo_centroid:  [f64; 2],     // [lon, lat]
    pub track_id:      Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TargetClass {
    SurfaceVessel { length_m: f32 },
    Aircraft,
    Vehicle { vehicle_type: String },
    Personnel,
    Installation,
    Unknown,
}

/// Main imaging pipeline processor.
pub struct ImagingPipeline {
    pub config: PipelineConfig,
}

#[derive(Debug, Clone)]
pub struct PipelineConfig {
    pub enable_change_detection: bool,
    pub enable_object_detection: bool,
    pub enable_geo_registration: bool,
    pub detection_threshold:     f32,
    pub onnx_model_path:         String,
}

impl ImagingPipeline {
    pub fn new(config: PipelineConfig) -> Self {
        Self { config }
    }

    pub async fn process(&self, frame: ImagingFrame) -> Result<ProcessedScene> {
        let detections = if self.config.enable_object_detection {
            object_detection::run(&frame, self.config.detection_threshold).await?
        } else {
            vec![]
        };

        let change_mask = if self.config.enable_change_detection {
            change_detection::compute_mask(&frame).await.ok()
        } else {
            None
        };

        let geo_json = geo_registration::to_geojson(&frame, &detections)?;

        Ok(ProcessedScene {
            id:           Uuid::new_v4(),
            source_frame: frame.id,
            detections,
            change_mask,
            geo_json,
            processed_at: Utc::now(),
            confidence:   0.92,
        })
    }
}
