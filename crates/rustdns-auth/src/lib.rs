//! Stateless signatures backed by authoritative, revocable sessions.
#![forbid(unsafe_code)]
mod captcha;
mod font;
mod jwt;
mod password;
mod router_tree;
mod service;

pub use router_tree::{build_routers, menu_allowed};
pub use service::AuthService;
