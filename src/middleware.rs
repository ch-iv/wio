use axum::{
    body::Body,
    http::Request,
    middleware::Next,
    response::Response,
};

// Extract the subdomain from the request and insert it into the extensions
pub async fn subdomain_handler(
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let host = req.headers().get("host").and_then(|h| h.to_str().ok());
    let subdomain = host.and_then(|h| h.split('.').nth(0).map(String::from));

    if let Some(subdomain) = subdomain {
        req.extensions_mut().insert(subdomain);
    }

    next.run(req).await
}
