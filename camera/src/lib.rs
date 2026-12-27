pub mod app;
pub mod config;
pub use app::build_app;

pub const SERVICE_NAME: &str = "camera";

#[cfg(test)]
mod tests {
    #[test]
    fn service_name_is_camera() {
        assert_eq!(super::SERVICE_NAME, "camera");
    }
}
