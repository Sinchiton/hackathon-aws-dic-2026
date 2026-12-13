use std::sync::Arc;

use lambda_http::{run, service_fn};
use vitalgraph_api::{handler, AppState};

#[tokio::main]
async fn main() -> Result<(), lambda_http::Error> {
    let state = Arc::new(build_state()?);
    run(service_fn(move |request| {
        let state = Arc::clone(&state);
        async move { handler(request, state).await }
    }))
    .await
}

/// Con bucket configurado (Lambda desplegada) usa S3/Bedrock; sin él, fixtures y archivos locales.
fn build_state() -> Result<AppState, vitalgraph_api::AppInitError> {
    #[cfg(feature = "aws")]
    if std::env::var_os("VITALGRAPH_CASES_BUCKET").is_some() {
        return AppState::from_env();
    }
    AppState::local()
}
