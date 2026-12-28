pub mod app;
pub mod config;
pub mod db;
pub mod domain;
pub mod error;
pub mod repositories;
pub mod shutdown;
pub mod state;
pub mod telemetry;
pub use app::build_app;
pub use state::AppState;

pub const SERVICE_NAME: &str = "camera";

#[cfg(test)]
mod tests {
    #[test]
    fn service_name_is_camera() {
        assert_eq!(super::SERVICE_NAME, "camera");
    }
}
