use std::{collections::HashMap, net::SocketAddr};

use secrecy::SecretString;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("CAMERA_BIND_ADDRESS is invalid")]
    InvalidBindAddress,
    #[error("CAMERA_ADMIN_TOKEN must not be empty")]
    EmptyAdminToken,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub bind_address: SocketAddr,
    pub database_url: Option<SecretString>,
    pub tmdb_api_key: Option<SecretString>,
    pub cloudinary_api_secret: Option<SecretString>,
    pub admin_token: Option<SecretString>,
}

impl AppConfig {
    pub fn from_environment() -> Result<Self, ConfigError> {
        dotenvy::dotenv().ok();
        Self::from_values(std::env::vars())
    }

    pub fn from_values<I, K, V>(values: I) -> Result<Self, ConfigError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let values = values
            .into_iter()
            .map(|(key, value)| (key.as_ref().to_owned(), value.as_ref().to_owned()))
            .collect::<HashMap<_, _>>();

        let bind_address = values
            .get("CAMERA_BIND_ADDRESS")
            .map(String::as_str)
            .unwrap_or("127.0.0.1:3000")
            .parse()
            .map_err(|_| ConfigError::InvalidBindAddress)?;

        let admin_token = match values.get("CAMERA_ADMIN_TOKEN") {
            Some(value) if value.is_empty() => return Err(ConfigError::EmptyAdminToken),
            Some(value) => Some(SecretString::new(value.clone().into())),
            None => None,
        };

        Ok(Self {
            bind_address,
            database_url: optional_secret(&values, "DATABASE_URL"),
            tmdb_api_key: optional_secret(&values, "TMDB_API_KEY"),
            cloudinary_api_secret: optional_secret(&values, "CLOUDINARY_API_SECRET"),
            admin_token,
        })
    }
}

fn optional_secret(values: &HashMap<String, String>, key: &str) -> Option<SecretString> {
    values
        .get(key)
        .filter(|value| !value.is_empty())
        .map(|value| SecretString::new(value.clone().into()))
}

#[cfg(test)]
mod tests {
    use super::{AppConfig, ConfigError};

    #[test]
    fn uses_a_local_bind_address_when_none_is_given() {
        let config = AppConfig::from_values(Vec::<(String, String)>::new())
            .expect("default configuration should be valid");

        assert_eq!(config.bind_address.to_string(), "127.0.0.1:3000");
    }

    #[test]
    fn rejects_an_invalid_bind_address() {
        let values = vec![(
            "CAMERA_BIND_ADDRESS".to_owned(),
            "not-an-address".to_owned(),
        )];

        assert_eq!(
            AppConfig::from_values(values).expect_err("invalid address should fail"),
            ConfigError::InvalidBindAddress
        );
    }

    #[test]
    fn rejects_an_empty_admin_token() {
        let values = vec![("CAMERA_ADMIN_TOKEN".to_owned(), String::new())];

        assert_eq!(
            AppConfig::from_values(values).expect_err("empty token should fail"),
            ConfigError::EmptyAdminToken
        );
    }
}
