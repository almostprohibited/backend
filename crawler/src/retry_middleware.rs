use std::time::Duration;

use reqwest::Response;
use reqwest_middleware::Error;
use reqwest_retry::{
    RetryTransientMiddleware, Retryable, RetryableStrategy, default_on_request_failure,
    policies::ExponentialBackoff,
};
use tracing::warn;

use crate::constants::{MAX_RETRY, PAGE_MAX_SECS_BACKOFF, PAGE_MIN_SECS_BACKOFF};

pub(crate) struct RetryStrategy;

impl RetryableStrategy for RetryStrategy {
    fn handle(&self, response: &Result<Response, Error>) -> Option<Retryable> {
        match response {
            Ok(finished_request) => {
                if finished_request.status().is_client_error()
                    || finished_request.status().is_server_error()
                {
                    warn!(
                        "Retrying request for {}, had gotten {}",
                        finished_request.url(),
                        finished_request.status()
                    );

                    return Some(Retryable::Transient);
                }

                None
            }
            Err(err) if err.is_decode() => {
                warn!(
                    "Got decoding error for '{:?}' ({:?}) (assuming retryable)",
                    err.url(),
                    err.status()
                );

                Some(Retryable::Transient)
            }
            Err(err) => {
                warn!("Failed to make request: {err:?}");

                return default_on_request_failure(err);
            }
        }
    }
}

pub(crate) fn get_retry_middleware() -> RetryTransientMiddleware<ExponentialBackoff, RetryStrategy>
{
    let retry_policy = ExponentialBackoff::builder()
        .retry_bounds(
            Duration::from_secs(PAGE_MIN_SECS_BACKOFF),
            Duration::from_secs(PAGE_MAX_SECS_BACKOFF),
        )
        .build_with_max_retries(MAX_RETRY);

    RetryTransientMiddleware::new_with_policy_and_strategy(retry_policy, RetryStrategy)
}
