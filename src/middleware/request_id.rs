use axum::{
    extract::Request,
    http::HeaderValue,
    response::Response,
};
use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};
use tower::{Layer, Service};
use uuid::Uuid;

/// Request ID middleware layer for tracing requests
#[derive(Clone)]
pub struct RequestIdLayer {}

impl RequestIdLayer {
    pub fn new() -> Self {
        Self {}
    }
}

impl<S> Layer<S> for RequestIdLayer {
    type Service = RequestIdMiddleware<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RequestIdMiddleware { inner }
    }
}

/// Request ID middleware service
#[derive(Clone)]
pub struct RequestIdMiddleware<S> {
    inner: S,
}

impl<S> Service<Request> for RequestIdMiddleware<S>
where
    S: Service<Request, Response = Response> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request) -> Self::Future {
        let clone = self.inner.clone();
        let mut inner = std::mem::replace(&mut self.inner, clone);

        Box::pin(async move {
            let (request, request_id) = add_request_id(request);
            let mut response = inner.call(request).await?;
            
            // Add request ID to response headers
            response.headers_mut().insert(
                "x-request-id",
                HeaderValue::from_str(&request_id).unwrap(),
            );
            
            Ok(response)
        })
    }
}

/// Add request ID to the request
fn add_request_id(mut request: Request) -> (Request, String) {
    // Check if request already has a request ID
    let request_id = if let Some(existing_id) = request.headers().get("x-request-id") {
        existing_id.to_str().map(|s| s.to_string()).unwrap_or_else(|_| {
            let new_id = generate_request_id();
            tracing::warn!("Invalid x-request-id header, generating new ID: {}", new_id);
            new_id
        })
    } else {
        // Generate new request ID
        generate_request_id()
    };
    
    // Add request ID to request headers if not present
    if !request.headers().contains_key("x-request-id") {
        request.headers_mut().insert(
            "x-request-id",
            HeaderValue::from_str(&request_id).unwrap(),
        );
    }
    
    // Add request ID to extensions for access in handlers
    request.extensions_mut().insert(RequestId(request_id.clone()));
    
    // Add request ID to tracing span
    tracing::Span::current().record("request_id", &request_id);
    
    (request, request_id)
}

/// Generate a new request ID
fn generate_request_id() -> String {
    Uuid::new_v4().to_string()
}

/// Request ID wrapper type
#[derive(Debug, Clone)]
pub struct RequestId(pub String);

impl RequestId {
    pub fn get(&self) -> &str {
        &self.0
    }
}

/// Utility function to extract request ID from request extensions
pub fn get_request_id(request: &Request) -> Option<String> {
    request
        .extensions()
        .get::<RequestId>()
        .map(|id| id.0.clone())
}

/// Extract request ID from headers
pub fn extract_request_id_from_headers(request: &Request) -> Option<String> {
    request
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(|s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue};

    #[test]
    fn test_generate_request_id() {
        let id1 = generate_request_id();
        let id2 = generate_request_id();
        
        // IDs should be different
        assert_ne!(id1, id2);
        
        // IDs should be valid UUIDs
        assert!(Uuid::parse_str(&id1).is_ok());
        assert!(Uuid::parse_str(&id2).is_ok());
    }

    #[test]
    fn test_request_id_wrapper() {
        let request_id = RequestId("test-id-123".to_string());
        assert_eq!(request_id.get(), "test-id-123");
    }
}