use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers;

pub fn routes(route: &mut Router) {
    route.get("/health", async || {
        Json(json!({
            "status": "ok",
            "service": "fitsense-backend",
            "version": env!("CARGO_PKG_VERSION"),
        }))
    });
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/v1/content/settings", handlers::content::settings);
    route.get("/v1/content/text", handlers::content::text);

    route.get("/v1/users/me", handlers::profile::show);
    route.put("/v1/users/me", handlers::profile::upsert);

    route.get("/v1/home", handlers::home::show);

    route.get("/v1/health/summary", handlers::health::summary);
    route.get("/v1/health/measurements", handlers::health::list_measurements);
    route.post("/v1/health/measurements", handlers::health::create_measurement);
    route.get("/v1/health/alerts", handlers::health::list_alerts);

    route.get("/v1/health/assessment", handlers::health_intelligence::assessment);
    route.get(
        "/v1/intelligence/health/screening",
        handlers::health_intelligence::screening,
    );
    route.get(
        "/v1/health/symptoms/catalog",
        handlers::health_intelligence::symptom_catalog,
    );
    route.post(
        "/v1/health/symptoms/check",
        handlers::health_intelligence::check_symptoms,
    );
    route.get(
        "/v1/health/symptoms/history",
        handlers::health_intelligence::symptom_history,
    );

    route.get("/v1/activity/overview", handlers::activity::overview);
    route.post("/v1/activity", handlers::activity::create);
    route.post(
        "/v1/intelligence/activity/predict",
        handlers::intelligence::activity_prediction,
    );

    route.get("/v1/workouts/overview", handlers::workout::overview);
    route.post("/v1/workouts/sessions", handlers::workout::save_session);

    route.get("/v1/progress/overview", handlers::progress::overview);
    route.get("/v1/insights", handlers::insights::feed);

    route.get("/v1/goals", handlers::goals::show);
    route.put("/v1/goals", handlers::goals::update);

    route.get("/v1/nutrition", handlers::nutrition::index);
    route.post("/v1/nutrition", handlers::nutrition::store);

    route.get("/v1/body-metrics", handlers::body::index);
    route.post("/v1/body-metrics", handlers::body::store);

    route.get("/v1/integrations/strava", handlers::integrations::status);
    route.get(
        "/v1/integrations/strava/authorize-url",
        handlers::integrations::authorize_url,
    );
    route.post("/v1/integrations/strava/exchange", handlers::integrations::exchange);
    route.post("/v1/integrations/strava/sync", handlers::integrations::sync);
    route.delete("/v1/integrations/strava", handlers::integrations::disconnect);
}
