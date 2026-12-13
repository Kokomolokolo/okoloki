use std::path::PathBuf;

use axum::Router;
use sqlx::SqlitePool;
use tower_http::services::{ServeDir, ServeFile};

pub fn routes() -> Router<SqlitePool> {
    let base = PathBuf::from("../frontend");
    Router::new()
        // serve the static folders
        .nest_service("/static", ServeDir::new(base.join("static")))
        .nest_service("/textures", ServeDir::new(base.join("textures")))
        .nest_service("/assets", ServeDir::new(base.join("assets")))
        .route_service("/", ServeFile::new(base.join("templates/homepage.html")))
        .route_service(
            "/accounts",
            ServeFile::new(base.join("templates/accounts.html")),
        )
        .route_service(
            "/bevcraft",
            ServeFile::new(base.join("templates/bevcraft.html")),
        )
        .route_service(
            "/tiktok_wrapped",
            ServeFile::new(base.join("templates/tiktok_wrapped.html")),
        )
        .route_service("/mnist", ServeFile::new(base.join("templates/mnist.html")))
        .route_service(
            "/dungeon",
            ServeFile::new(base.join("templates/dungeon.html")),
        )
        .route_service(
            "/procedual_plantes",
            ServeFile::new(base.join("templates/procedual_plantes.html")),
        )
        .route_service(
            "/voxxel_engine",
            ServeFile::new(base.join("templates/voxxel_engine.html")),
        )
        .route_service(
            "/winter_game",
            ServeFile::new(base.join("templates/bevy_winter.html")),
        )
        .route_service(
            "/minesweeper",
            ServeFile::new(base.join("templates/minesweeper.html")),
        )
        .route_service(
            "/boid_sim",
            ServeFile::new(base.join("templates/boid_sim.html")),
        )
        .route_service(
            "/game_of_life",
            ServeFile::new(base.join("templates/game_of_life.html")),
        )
        .route_service(
            "/particle_sim",
            ServeFile::new(base.join("templates/particle_sim.html")),
        )
        .route_service(
            "/soft_bodies",
            ServeFile::new(base.join("templates/soft_bodies.html")),
        )
        .route_service(
            "/falling_sand",
            ServeFile::new(base.join("templates/falling_sand.html")),
        )
        .route_service(
            "/cat_memory",
            ServeFile::new(base.join("templates/cat_memory.html")),
        )
        .route_service(
            "/planet_sim",
            ServeFile::new(base.join("templates/planet_sim.html")),
        )
        .route_service("/pong", ServeFile::new(base.join("templates/pong.html")))
        .route_service(
            "/backjack",
            ServeFile::new(base.join("templates/backjack.html")),
        )
        .route_service(
            "/imposter",
            ServeFile::new(base.join("templates/imposter.html")),
        )
        .route_service(
            "/office",
            ServeFile::new(base.join("templates/errorsoftheoffice.html")),
        )
        .route_service(
            "/the_long_flight",
            ServeFile::new(base.join("templates/flying_adventure.html")),
        )
        .fallback_service(ServeFile::new(base.join("templates/index.html")))
}
