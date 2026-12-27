pub const SERVICE_NAME: &str = "camera";

#[cfg(test)]
mod tests {
    #[test]
    fn service_name_is_camera() {
        assert_eq!(super::SERVICE_NAME, "camera");
    }
}
