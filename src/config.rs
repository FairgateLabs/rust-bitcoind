use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct BitcoindConfig {
    pub container_name: String,
    pub image: String,
    pub hash: Option<String>,
}

impl BitcoindConfig {
    pub fn new(container_name: String, image: String, hash: Option<String>) -> Self {
        Self {
            container_name,
            image,
            hash,
        }
    }
}

impl Default for BitcoindConfig {
    fn default() -> Self {
        Self {
            container_name: "bitcoin-regtest".to_string(),
            image: "bitcoin/bitcoin:32.1".to_string(),
            hash: Some(
                "sha256:4c7b3041e3be2f48ed8422d235067d583f5bc37d157682932a29fa4f437dfec8"
                    .to_string(),
            ),
        }
    }
}
