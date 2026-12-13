use std::sync::Arc;

use lambda_http::{run, service_fn};
use vitalgraph_api::{handler, AppState};

#[tokio::main]
async fn main() -> Result<(), lambda_http::Error> {
    #[cfg(feature = "aws")]
    let state = Arc::new(AppState::from_env()?);
    #[cfg(not(feature = "aws"))]
    let state = Arc::new(AppState::local()?);
    run(service_fn(move |request| {
        let state = Arc::clone(&state);
        async move { handler(request, state).await }
    }))
    .await
}
