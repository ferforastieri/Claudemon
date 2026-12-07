mod canonical_origin;
mod handle_inertia_requests;
mod security_headers;

pub use canonical_origin::canonical_origin as add_canonical_origin;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use security_headers::security_headers as add_security_headers;
