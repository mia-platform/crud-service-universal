use axum::{
    extract::Request,
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use tower::{Layer, Service};
use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};

/// Authentication middleware layer
#[derive(Clone)]
pub struct AuthLayer {}

impl AuthLayer {
    pub fn new() -> Self {
        Self {}
    }
}

impl<S> Layer<S> for AuthLayer {
    type Service = AuthMiddleware<S>;

    fn layer(&self, inner: S) -> Self::Service {
        AuthMiddleware { inner }
    }
}

/// Authentication middleware service
#[derive(Clone)]
pub struct AuthMiddleware<S> {
    inner: S,
}

impl<S> Service<Request> for AuthMiddleware<S>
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
            let request = authenticate_request(request).await;
            inner.call(request).await
        })
    }
}

/// Authenticate the incoming request
async fn authenticate_request(mut request: Request) -> Request {
    let headers = request.headers();
    
    // Extract user ID from headers
    let user_id = extract_user_id(headers);
    
    // Add user context to request extensions
    if let Some(user_id) = user_id {
        request.extensions_mut().insert(UserContext {
            user_id,
            roles: Vec::new(), // TODO: Extract roles from JWT or database
            permissions: Vec::new(), // TODO: Extract permissions
        });
    }
    
    request
}

/// Extract user ID from request headers
fn extract_user_id(headers: &HeaderMap) -> Option<String> {
    // Try common header names for user identification
    let header_names = [
        "user-id",
        "userid", 
        "x-user-id",
        "x-userid",
        "mia-userid",
        "authorization", // For JWT tokens
    ];
    
    for header_name in &header_names {
        if let Some(value) = headers.get(*header_name) {
            if let Ok(value_str) = value.to_str() {
                if *header_name == "authorization" {
                    // Handle JWT tokens
                    if let Some(user_id) = extract_user_from_jwt(value_str) {
                        return Some(user_id);
                    }
                } else {
                    // Direct user ID header
                    return Some(value_str.to_string());
                }
            }
        }
    }
    
    None
}

/// Extract user ID from JWT token
fn extract_user_from_jwt(auth_header: &str) -> Option<String> {
    // Remove "Bearer " prefix if present
    let token = if auth_header.starts_with("Bearer ") {
        &auth_header[7..]
    } else {
        auth_header
    };
    
    // TODO: Implement proper JWT validation and user extraction
    // For now, this is a placeholder that would need proper JWT library integration
    
    // This is a simplified example - in production you would:
    // 1. Validate the JWT signature
    // 2. Check expiration
    // 3. Extract claims
    // 4. Get user ID from claims
    
    tracing::debug!("JWT token received: {}", token);
    
    // Placeholder implementation
    None
}

/// User context information extracted from authentication
#[derive(Debug, Clone)]
pub struct UserContext {
    pub user_id: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

impl UserContext {
    /// Create an anonymous user context
    pub fn anonymous() -> Self {
        Self {
            user_id: "anonymous".to_string(),
            roles: vec!["anonymous".to_string()],
            permissions: Vec::new(),
        }
    }
    
    /// Check if user has a specific role
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(&role.to_string())
    }
    
    /// Check if user has a specific permission
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.contains(&permission.to_string())
    }
    
    /// Check if user is anonymous
    pub fn is_anonymous(&self) -> bool {
        self.user_id == "anonymous"
    }
}

/// Utility function to extract user context from request extensions
pub fn get_user_context(request: &Request) -> UserContext {
    request
        .extensions()
        .get::<UserContext>()
        .cloned()
        .unwrap_or_else(UserContext::anonymous)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue};

    #[test]
    fn test_extract_user_id() {
        let mut headers = HeaderMap::new();
        
        // Test direct user ID header
        headers.insert("user-id", HeaderValue::from_static("user123"));
        assert_eq!(extract_user_id(&headers), Some("user123".to_string()));
        
        // Test different header name
        headers.clear();
        headers.insert("userid", HeaderValue::from_static("user456"));
        assert_eq!(extract_user_id(&headers), Some("user456".to_string()));
        
        // Test missing header
        headers.clear();
        assert_eq!(extract_user_id(&headers), None);
    }

    #[test]
    fn test_user_context() {
        let user = UserContext {
            user_id: "user123".to_string(),
            roles: vec!["admin".to_string(), "user".to_string()],
            permissions: vec!["read".to_string(), "write".to_string()],
        };
        
        assert!(user.has_role("admin"));
        assert!(user.has_role("user"));
        assert!(!user.has_role("guest"));
        
        assert!(user.has_permission("read"));
        assert!(user.has_permission("write"));
        assert!(!user.has_permission("delete"));
        
        assert!(!user.is_anonymous());
    }

    #[test]
    fn test_anonymous_user() {
        let user = UserContext::anonymous();
        
        assert!(user.is_anonymous());
        assert_eq!(user.user_id, "anonymous");
        assert!(user.has_role("anonymous"));
        assert!(!user.has_permission("write"));
    }
}