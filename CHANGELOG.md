# Changelog

All notable changes to this project are documented in this file.

## 2026-12-13

- Commit: Redesigned cars, desert track, and pre-race selection with Sculta GLBs.
  - Menu: race flow through car and scenery selection before start; `Activate`, keyboard focus, and `ui_picking`; fixed chip highlight with `Interaction` on buttons.
  - Vehicles: three Sculta bodies (sedan, sport, hatch) with `wheel.glb` on axles; GLB orientation fix; dynamic paint via `CarPaint` / `paint_car_bodies`; `PlayerModel` and `PlayerColor` settings.
  - Track: circuit and desert asphalt visuals from GLB; desert spline layout and `TrackLayout::desert()`; procedural collider kept; layout switches on start race.
  - Scenery and safety: desert selectable via `Scenery`; taller guard barriers; faster rescue when far off track (`BEYOND_BARRIER`).
  - Dependencies and docs: `bevy_gltf`, `png`, and `ui_picking` in Cargo.toml; README notes updated.
- Commit: Updated Bevy 0.20 and Avian 0.8 with API fixes.
  - Upgraded Bevy 0.20.1 and Avian3D 0.8, enabled `render_dev_tools` for the FPS overlay, and adapted physics/UI code to the new APIs.
  - Documented dependency versions in the README.

## 2026-10-12

- Commit: Renamed Cargo package to use hyphen convention.
  - Aligned the Cargo package name with the repository folder and Rust naming conventions.
- Commit: Standardized README License section.
  - Improved the project documentation and clarified how the project is used or maintained.

## 2026-08-16

- Commit: Add FPS counter, steering sensitivity and credits screens to the menu.
  - Introduced or expanded the functionality described by this commit.

## 2026-08-08

- Commit: Add Racing Car 3D game with procedural track, raycast vehicle physics, AI opponents, and dev tools.
  - Improved automated build, analysis, testing, or delivery checks for the project.

## 2026-08-01

- Commit: Initial commit.
  - Established the initial project structure and baseline implementation.
