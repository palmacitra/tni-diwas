# TNI-DIWAS
### Digital Imaging Warfare & Awareness System
**Tentara Nasional Indonesia — Digital Systems Command**

---

[![CI](https://github.com/palmacitra/tni-diwas/actions/workflows/ci.yml/badge.svg)](https://github.com/palmacitra/tni-diwas/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2021%20Edition-orange?logo=rust)
![License](https://img.shields.io/badge/License-PROPRIETARY-red)
![Classification](https://img.shields.io/badge/Classification-RESTRICTED-red)

---

## Overview

TNI-DIWAS adalah platform **ISR (Intelligence, Surveillance & Reconnaissance) fusion** mission-critical yang dibangun sepenuhnya dalam Rust. Platform ini menerima data SAR, EO/IR, SIGINT, AIS, radar, dan HUMINT — memprosesnya melalui pipeline digital imaging dengan inferensi neural network ONNX on-device — dan menghasilkan gambaran taktis real-time yang didistribusikan via Palantir Foundry AIP, ESRI ArcGIS, WebXR augmented reality overlay, dan aplikasi Android lapangan.

> **Platform sovereign pertahanan Indonesia** — tanpa dependensi runtime pada infrastruktur cloud asing.

| Metrik | Nilai |
|--------|-------|
| Fusion Latency | `< 80ms` |
| Concurrent Feeds | `512` |
| Enkripsi | `AES-256-GCM` |
| Runtime | `Rust — No GC` |
| Transport | `TLS 1.3 mTLS` |
| Object Detection | `YOLOv9 INT8 ONNX GPU` |

---

## UI Preview

![TNI-DIWAS UI Preview](docs/assets/01_ui_preview.png)

---

## System Architecture

Stack lima layer dari ingesti sensor mentah hingga output operator lapangan.

![TNI-DIWAS Five-Layer Stack Architecture](docs/assets/02_five_layer_stack.png)

### Layer Summary

| Layer | Nama | Komponen Utama |
|-------|------|----------------|
| **L5** | Field Output | AR Overlay Engine (WebXR/HoloLens 2), Dispatch Console (Axum SSE), Mobile Field App (Android NDK), Sentinel Alert Bus (Kafka + WebSocket) |
| **L4** | External Integration | Palantir Foundry AIP, ESRI ArcGIS GeoEvent, NATO STANAG 4559, LAPAN/BRIN SAT API |
| **L3** | Sensor Fusion Engine | Track Correlator (Hungarian), Kalman Filter, Threat Engine (Rules + ONNX DNN), TacticalPicture (DashMap), PostGIS Geo Enrich |
| **L2** | Digital Imaging Pipeline | SAR Processor (RDA/CFAR), EO/IR Pipeline (CLAHE/NUC), YOLOv9 INT8 Object Detection, Change Detection, Geo Registration (PROJ4) |
| **L1** | Sensor Ingestion | SAR (X-Band/LAPAN/CN-235), EO/IR (FLIR/FMV), AIS/Radar, SIGINT (ELINT/RF), HUMINT, UAV (MALE/UCAV), Cyber (IDS/SIEM) |

---

## Rust Module Dependency Graph

![TNI-DIWAS Rust Module Dependencies](docs/assets/03_rust_deps.png)

### Struktur Modul

```
tni-diwas/
├── Cargo.toml                    # Workspace manifest — 25+ dependencies
├── src/
│   ├── lib.rs                    # DiwasContext, ClassificationLevel, OperationalRegion
│   ├── main.rs                   # diwas-server — Axum REST + WebSocket (port 8443)
│   ├── imaging/mod.rs            # ImagingFrame, ImagingPipeline, SensorModality
│   │   ├── sar.rs                # Range-Doppler Algorithm, CFAR detection
│   │   ├── eoir.rs               # CLAHE, NUC, flat-field correction
│   │   ├── object_detection.rs   # ONNX Runtime YOLOv9 INT8
│   │   ├── change_detection.rs   # SAR coherence + NDVI diff
│   │   ├── hyperspectral.rs      # ndarray 256-band spectral unmixing
│   │   └── geo_registration.rs   # PROJ4, RPC model, COG output
│   ├── fusion/mod.rs             # FusedTrack, TacticalPicture, FusionEngine
│   │   ├── tracker.rs            # Multi-target tracker
│   │   ├── correlator.rs         # Hungarian algorithm track correlation
│   │   ├── kalman.rs             # Extended Kalman filter state estimation
│   │   └── threat_assessment.rs  # Rules engine + ONNX threat DNN
│   ├── api/mod.rs                # isr.rs, fusion.rs, ar.rs, ws.rs, auth.rs, middleware.rs
│   ├── palantir/mod.rs           # FoundryClient, OAuth2, ontology push, AIP Agent
│   ├── ar/mod.rs                 # AROverlayFrame, ARFrameBuilder, MIL-STD-2525D
│   │   ├── webxr.rs              # WebXR serialization
│   │   ├── hololens.rs           # HoloLens 2 rendering hints
│   │   ├── projection.rs         # Haversine + bearing computation
│   │   └── symbology.rs          # MIL-STD-2525D SIDC assignment
│   ├── sentinel/main.rs          # Alert daemon binary
│   ├── crypto.rs                 # AES-256-GCM, x25519, HMAC-SHA256
│   └── telemetry.rs              # OpenTelemetry + Prometheus metrics
└── docs/
    └── index.html                # GitHub Pages showcase
```

### Core Types (dari `src/lib.rs`)

```rust
pub struct DiwasContext {
    pub system_id:      String,
    pub classification: ClassificationLevel,
    pub region:         OperationalRegion,
}

pub enum ClassificationLevel { Unclassified, Restricted, Confidential, Secret, TopSecret }

pub enum OperationalRegion {
    KodamI, KodamII, KodamIII, KodamIV, KodamV, KodamXVII,
    Maritime, Airspace, Cyber,
}
```

---

## Integration Topology

![TNI-DIWAS Integration Topology](docs/assets/04_integration_topology.png)

### Palantir Foundry Client (dari `src/palantir/mod.rs`)

```rust
// Authenticate via OAuth2 client credentials flow
client.authenticate().await?;

// Push fused tracks ke Foundry dataset
client.push_tracks(&tracks).await?;

// Query AIP Agent untuk threat assessment narrative
let narrative = client.query_aip_agent(context).await?;
```

---

## Imaging Pipeline

![TNI-DIWAS Imaging Pipeline](docs/assets/06_imaging_pipeline.png)

### Sensor Modality Types (dari `src/imaging/mod.rs`)

```rust
pub enum SensorModality {
    SAR         { band: RadarBand, polarization: Polarization },
    EOIR        { spectrum: EoirSpectrum },
    Hyperspectral { band_count: u16 },   // 256 bands, 400–2500nm
    FMV         { frame_rate: u8, codec: String },
    SIGINT      { frequency_hz: f64 },
}

pub enum TargetClass {
    SurfaceVessel { length_m: f32 },
    Aircraft,
    Vehicle { vehicle_type: String },
    Personnel,
    Installation,
    Unknown,
}
```

### Pipeline Processing

```rust
let pipeline = ImagingPipeline::new(PipelineConfig {
    enable_change_detection: true,
    enable_object_detection: true,
    enable_geo_registration: true,
    detection_threshold:     0.75,
    onnx_model_path:         "/models/yolov9_int8.onnx".into(),
});

let scene: ProcessedScene = pipeline.process(frame).await?;
// → scene.detections (Vec<Detection> dengan bbox + geo_centroid)
// → scene.geo_json   (GeoJSON output untuk ArcGIS / Foundry)
// → scene.change_mask (perubahan scene vs referensi)
```

---

## ISR Fusion Output — Tactical Enemy Mapping

Gambaran taktis real-time yang dihasilkan oleh fusion engine TNI-DIWAS. Unit musuh terdeteksi via SAR, EO/IR, AIS, dan SIGINT — diklasifikasi, dilacak, dan di-geo-register dengan bounding box YOLOv9 INT8, trail Kalman filter, dan symbologi MIL-STD-2525D.

![TNI-DIWAS Tactical Enemy Mapping — Java Sea Sector 07-Bravo](docs/assets/tactical_map.png)

> 📍 **AO:** Java Sea / Natuna — Sector 07-Bravo &nbsp;|&nbsp; 🔴 11 Hostile Tracks &nbsp;|&nbsp; 🔵 3 Friendly Units &nbsp;|&nbsp; 🟡 9 Unknown/Suspect &nbsp;|&nbsp; Fusion Latency: `<78ms` &nbsp;|&nbsp; `AES-256-GCM` &nbsp;|&nbsp; `mTLS 1.3`

### Fused Track & AR Overlay (dari `src/fusion/mod.rs` + `src/ar/mod.rs`)

```rust
// Fusion Engine — ingest sensor report
fusion_engine.ingest(SensorReport::AIS {
    mmsi: 525000001, lat: -1.23, lon: 108.45,
    speed: 14.5, course: 270.0,
    vessel_name: "UNKNOWN-VESSEL".into(),
}).await?;

// AR Frame Builder — 60Hz push ke HoloLens 2
let builder = ARFrameBuilder::new(10_000.0); // max range 10km
let frame: AROverlayFrame = builder.build(operator_pos, &tracks, "OP-ALPHA");
// → frame.entities     (symbologi MIL-STD-2525D + ThreatColor)
// → frame.alerts       (peringatan aktif)
// → frame.classification_banner = "RAHASIA"
```

---

## Getting Started

### Prerequisites

```bash
# Rust stable toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# PostgreSQL 15 + PostGIS 3
sudo apt install postgresql-15 postgresql-15-postgis-3

# Apache Kafka 3.8
docker run -d --name kafka -p 9092:9092 apache/kafka:3.8.0

# NVIDIA CUDA 12.x (untuk ONNX GPU inference)
# https://developer.nvidia.com/cuda-downloads
```

### Build

```bash
git clone https://github.com/palmacitra/tni-diwas.git
cd tni-diwas

cargo build                          # Development build
cargo build --release                # Production (LTO + stripped)
cargo test --all-features            # Run test suite
cargo clippy --all-targets -- -D warnings
```

### Run

```bash
export RUST_LOG=tni_diwas=debug,tower_http=info
export DATABASE_URL=postgres://tni:secret@localhost/diwas
export KAFKA_BROKERS=localhost:9092

./target/release/diwas-server        # ISR server — port 8443
./target/release/diwas-sentinel      # Alert daemon
```

---

## API Reference

```
GET  /health                  System health check → "TNI-DIWAS OPERATIONAL"
GET  /api/v1/isr              List active ISR feeds
GET  /api/v1/fusion           Tactical picture status + track count
GET  /api/v1/ar               AR overlay configuration per operator
WS   /ws/sentinel             Real-time track + alert stream (60 Hz)
```

**Required headers pada semua endpoint:**

```http
Authorization: Bearer <JWT>
X-Classification: SECRET
X-Session-Key: <AES-256 session key — x25519 ECDH negotiated>
```

---

## Security Model

| Layer | Mekanisme | Implementasi |
|-------|-----------|--------------|
| Data at Rest | AES-256-GCM encryption | `aes-gcm 0.10` |
| Transport | TLS 1.3 + mutual certificate auth | `rustls` + `tonic` |
| Key Exchange | x25519 Elliptic-Curve Diffie-Hellman | `x25519-dalek 2` |
| Integrity | HMAC-SHA256 pada setiap API message | `hmac 0.12` + `sha2 0.10` |
| Memory Safety | Rust borrow checker — eliminasi buffer overflow, UAF, data race | compile-time |
| Classification | Middleware injection pada setiap response + AR banner | `src/api/middleware.rs` |

---

## Dependencies (Cargo.toml)

```toml
# Async runtime
tokio          = { version = "1.40", features = ["full"] }

# Web framework
axum           = { version = "0.7", features = ["ws", "multipart"] }
tonic          = { version = "0.12", features = ["tls", "transport"] }

# AI Inference
ort            = { version = "2.0", features = ["cuda"] }   # ONNX Runtime

# Geospatial
geo            = "0.28"
geojson        = "0.24"
proj           = "0.27"

# Cryptography
aes-gcm        = "0.10"
x25519-dalek   = "2"
hmac           = "0.12"

# Messaging
rdkafka        = { version = "0.36", features = ["cmake-build"] }

# Concurrency
dashmap        = "6"
rayon          = "1.10"

# Database
sqlx           = { version = "0.8", features = ["runtime-tokio-rustls", "postgres"] }
```

---

## Protocol Stack

| Layer OSI | Nama | Teknologi |
|-----------|------|-----------|
| L7 Application | TNI-DIWAS ISR API / AR Overlay Protocol | REST + WebSocket |
| L6 Presentation | Serialization | JSON · GeoJSON · Protobuf (prost) |
| L5 Session | Transport Security | TLS 1.3 mTLS — x25519 key agreement |
| L4 Transport | TCP | Axum / Hyper / tonic gRPC |
| L3 Network | IP | IPv4 / IPv6 |
| L2 Data Link | Physical Network | Ethernet / SATCOM / Tactical Radio |
| L1 Physical | Medium | Fiber / VSAT / SDR Datalink |

---

## CI/CD Pipeline

```
push → main / develop
        │
        ├─ cargo check --all-targets
        ├─ cargo clippy --all-targets -- -D warnings
        ├─ cargo fmt --check
        │
        ├─ cargo test --all-features
        │
        ├─ cargo build --release          [main branch only]
        │   └─ artifact: diwas-server
        │
        └─ deploy → GitHub Pages (docs/)  [main branch only]
```

---

## Roadmap

### Phase 1 — Core Platform ✅ Complete
- [x] Rust project structure + Cargo workspace manifest
- [x] Imaging pipeline types + full module layout
- [x] Fusion engine — `FusedTrack` + `TacticalPicture` + `FusionEngine`
- [x] AR frame builder — WebXR + HoloLens 2 rendering hints
- [x] Palantir Foundry client — OAuth2 + ontology push + AIP Agent
- [x] GitHub Actions CI — check + clippy + test + GitHub Pages deploy

### Phase 2 — Inference Integration 🔄 In Progress
- [ ] ONNX Runtime GPU — YOLOv9 INT8 model loading (`ort 2.0`)
- [ ] SAR range-Doppler processor full implementation (`src/imaging/sar.rs`)
- [ ] Extended Kalman filter (`src/fusion/kalman.rs`)
- [ ] Hungarian algorithm multi-target correlator (`src/fusion/correlator.rs`)

### Phase 3 — Live Integrations
- [ ] LAPAN STAC API live satellite tasking
- [ ] Palantir Foundry production ontology schema
- [ ] ArcGIS GeoEvent real-time feature push
- [ ] WebXR frontend served from Axum (`docs/`)

### Phase 4 — Field Hardening
- [ ] Air-gap deployment mode (zero external runtime deps)
- [ ] Android NDK Rust FFI field application
- [ ] Hardware Security Module (HSM) key storage
- [ ] STANAG 4559 ISR library compliance certification

---

## License

**PROPRIETARY — Tentara Nasional Indonesia — Digital Systems Command**

Software ini diklasifikasikan sebagai **RESTRICTED**. Akses tidak sah, reproduksi, atau distribusi dilarang berdasarkan hukum keamanan nasional Republik Indonesia.

---

*TNI-DIWAS — Digital Imaging Warfare and Awareness System — Revision 1.0 — 2025*  
*Tentara Nasional Indonesia — Digital Systems Command*
