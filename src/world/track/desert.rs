//! Adereços do deserto do Egito: pirâmides, dunas, palmeiras e obeliscos.
//!
//! Os modelos vêm do Sculta em `assets/models/desert_*.glb`, com a base no
//! solo (y = 0), então basta posicioná-los sobre `GROUND_Y`.

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

use crate::core::settings::DisplayQuality;
use crate::core::state::GameState;

use super::mesh::{GROUND_Y, VERGE_WIDTH};
use super::spline::TrackLayout;

/// Cenas GLB dos adereços do deserto, carregadas uma vez na inicialização.
#[derive(Resource, Clone)]
pub struct DesertScenes {
    pub pyramid: Handle<WorldAsset>,
    pub dune: Handle<WorldAsset>,
    pub palm: Handle<WorldAsset>,
    pub obelisk: Handle<WorldAsset>,
}

impl DesertScenes {
    pub fn load(asset_server: &AssetServer) -> Self {
        let scene =
            |file: &'static str| asset_server.load(GltfAssetLabel::Scene(0).from_asset(file));
        Self {
            pyramid: scene("models/desert_pyramid.glb"),
            dune: scene("models/desert_dune.glb"),
            palm: scene("models/desert_palm.glb"),
            obelisk: scene("models/desert_obelisk.glb"),
        }
    }
}

/// Espaçamento base entre dunas e palmeiras ao longo da pista, em metros.
const DUNE_SPACING: f32 = 70.0;
const PALM_SPACING: f32 = 40.0;

/// Espalha os adereços do deserto fora do acostamento.
pub fn spawn_desert_props(
    commands: &mut Commands,
    scenes: &DesertScenes,
    layout: &TrackLayout,
    quality: DisplayQuality,
) {
    let density = quality.scenery_density().max(0.2);

    // Pirâmides grandes e espaçadas, bem fora da pista.
    for (index, distance) in [-120.0f32, 60.0, 210.0].into_iter().enumerate() {
        let sample = layout.sample_at_distance(layout.wrap_distance(distance));
        let side = if index % 2 == 0 { 1.0 } else { -1.0 };
        let lateral = side * (sample.half_width + VERGE_WIDTH + 90.0);
        place(
            commands,
            scenes.pyramid.clone(),
            sample.center,
            sample.right * lateral,
            index as f32,
        );
    }

    // Dunas alternadas dos dois lados, com variação estável por índice.
    let dune_steps = (layout.length() / (DUNE_SPACING / density))
        .floor()
        .max(8.0) as usize;
    for i in 0..dune_steps {
        let distance = i as f32 * layout.length() / dune_steps as f32;
        let sample = layout.sample_at_distance(distance);
        let jitter = ((i * 2654435761) % 1000) as f32 / 1000.0;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let lateral = side * (sample.half_width + VERGE_WIDTH + 30.0 + jitter * 50.0);
        place(
            commands,
            scenes.dune.clone(),
            sample.center,
            sample.right * lateral,
            jitter * 6.0,
        );
    }

    // Palmeiras e obeliscos mais perto da pista, para dar referência de velocidade.
    let palm_steps = (layout.length() / (PALM_SPACING / density))
        .floor()
        .max(8.0) as usize;
    for i in 0..palm_steps {
        let distance = i as f32 * layout.length() / palm_steps as f32;
        let sample = layout.sample_at_distance(distance);
        let jitter = ((i * 1103515245 + 12345) % 1000) as f32 / 1000.0;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lateral = side * (sample.half_width + VERGE_WIDTH + 6.0 + jitter * 10.0);
        let scene = if i % 9 == 4 {
            scenes.obelisk.clone()
        } else {
            scenes.palm.clone()
        };
        place(
            commands,
            scene,
            sample.center,
            sample.right * lateral,
            jitter * std::f32::consts::TAU,
        );
    }
}

fn place(commands: &mut Commands, scene: Handle<WorldAsset>, center: Vec3, offset: Vec3, yaw: f32) {
    let base = (center + offset).with_y(GROUND_Y);
    commands.spawn((
        DespawnOnExit(GameState::Racing),
        WorldAssetRoot(scene),
        Transform::from_translation(base).with_rotation(Quat::from_rotation_y(yaw)),
    ));
}
