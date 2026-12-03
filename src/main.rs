mod handlers;
mod jobs;
mod models;

use laravel::{
    config::Config,
    embed::Embedded,
    http::{MiddlewareConfig, Request, Response, StatusCode, header},
    inertia::{self, Props, props},
    prelude::*,
};
use std::process::ExitCode;

const BUILD_ASSETS: Embedded = laravel::embed!("public/build");

struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            appName => laravel::config().app.name.clone(),
        })
    }
}

async fn serve_embedded_build(Params(path): Params<String>) -> Response {
    let clean_path = path.trim_start_matches('/');

    match BUILD_ASSETS.get(clean_path) {
        Some(bytes) => {
            let content_type = if clean_path.ends_with(".js") {
                "application/javascript; charset=utf-8"
            } else if clean_path.ends_with(".css") {
                "text/css; charset=utf-8"
            } else if clean_path.ends_with(".json") {
                "application/json"
            } else if clean_path.ends_with(".svg") {
                "image/svg+xml"
            } else if clean_path.ends_with(".woff2") {
                "font/woff2"
            } else {
                "application/octet-stream"
            };

            Response::new(bytes)
                .with_header(header::CONTENT_TYPE, content_type)
                .with_header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
        }
        None => Response::new((StatusCode::NOT_FOUND, "Not Found")),
    }
}

fn web(route: &mut Router) {
    route.get("/", handlers::dashboard);
    route.post("/applications", handlers::store);
    route.patch("/applications/{id}", handlers::update);
    route.delete("/applications/{id}", handlers::destroy);
    route.get("/build/{*path}", serve_embedded_build);
}

fn middleware(config: &mut MiddlewareConfig, _app_config: &Config) {
    config.web(|web| {
        web.append(inertia::middleware(HandleInertiaRequests));
    });
}

fn main() -> ExitCode {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_routing(|routing, _| {
            routing.web(web);
        })
        .with_middleware(middleware)
        .run()
}
