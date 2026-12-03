mod handlers;
mod jobs;
mod models;

use laravel::{
    config::Config,
    http::{MiddlewareConfig, Request},
    inertia::{self, Props, props},
    prelude::*,
};
use std::process::ExitCode;

struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            appName => laravel::config().app.name.clone(),
        })
    }
}

fn web(route: &mut Router) {
    route.get("/", handlers::dashboard);
    route.post("/applications", handlers::store);
    route.patch("/applications/{id}", handlers::update);
    route.delete("/applications/{id}", handlers::destroy);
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
