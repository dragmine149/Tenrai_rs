mod common;
mod endpoints;
mod test_macros;

use std::time::Duration;
use tenrai::TenraiAPI;

/// Build a client. This is used in every test.
///
/// If you wish to test server key aspects, include the `server-key` as an environment variable.
pub(crate) fn build_client() -> TenraiAPI {
    let mut builder = TenraiAPI::builder();
    builder.cache(Duration::from_secs(0));
    if let Some(sk) = option_env!("server_key") {
        builder.server_key(sk);
    }
    builder.build().unwrap()
}

/// - Returns `true` if a valid error occurred which we need to re-request for.
/// - Returns `false` elsewise.
pub(crate) async fn error<T>(result: &tenrai::Result<T>) -> bool {
    #[allow(
        clippy::collapsible_match,
        reason = "There could be reasons why we emit the other errors."
    )]
    match result {
        Ok(_) => false,
        Err(e) => match e {
            tenrai::errors::TenraiError::Tenrai(tenrai_apierror) => {
                match tenrai_apierror.error_type {
                    // Reattempt in case we hit an entry which doesn't exist.
                    tenrai::errors::MachineErrorType::ResourceNotFoundException => true,
                    _ => false,
                }
            }
            // This is because cloudflare was giving us some issues with long running tests.
            tenrai::errors::TenraiError::Reqwest(re) => {
                let sleep = re.is_timeout() || re.is_connect();
                if sleep {
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                }
                sleep
            }
            _ => false,
        },
    }
}
