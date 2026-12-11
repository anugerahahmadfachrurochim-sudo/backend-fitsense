use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn api_errors_use_the_stable_error_envelope(app: Application) {
    app.get("/api/v1/home")
        .header("x-request-id", "client-request")
        .await
        .assert_unauthorized()
        .assert_header("x-request-id", "client-request")
        .assert_json(json!({
            "error": {
                "code": "UNAUTHENTICATED",
                "message": "missing bearer token",
                "requestId": "client-request"
            }
        }))
        .assert_json_path("error.requestId", "client-request");
}
