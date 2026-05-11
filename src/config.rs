use serde::{Deserialize, Serialize};
use std::path::Path;

/// Configuration for a Zero Holonomy Consensus node cluster.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZHCConsensusConfig {
    /// Minimum active nodes required (Laman check: E >= 2V-3).
    pub min_nodes: usize,
    /// How often to check holonomy in milliseconds.
    pub check_interval_ms: u64,
    /// Max allowed holonomy deviation before triggering a violation.
    pub max_deviation: f64,
    /// 0.0–1.0 tolerance ratio for Byzantine nodes.
    pub tolerance_ratio: f64,
    /// Whether to encode trust via Pythagorean48.
    pub use_trust_encoding: bool,
}

impl Default for ZHCConsensusConfig {
    fn default() -> Self {
        Self {
            min_nodes: 5,
            check_interval_ms: 1000,
            max_deviation: 0.001,
            tolerance_ratio: 0.33,
            use_trust_encoding: false,
        }
    }
}

impl ZHCConsensusConfig {
    /// Create a new config with sensible defaults.
    pub fn new(min_nodes: usize) -> Self {
        Self {
            min_nodes,
            ..Default::default()
        }
    }

    /// Load configuration from a JSON file.
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let data = std::fs::read_to_string(path)?;
        let config: ZHCConsensusConfig = serde_json::from_str(&data)?;
        Ok(config)
    }

    /// Save configuration to a JSON file.
    pub fn to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(path, data)?;
        Ok(())
    }

    /// Validate the configuration.
    pub fn validate(&self) -> Result<(), String> {
        if self.min_nodes < 3 {
            return Err("min_nodes must be at least 3".into());
        }
        if self.check_interval_ms == 0 {
            return Err("check_interval_ms must be > 0".into());
        }
        if self.max_deviation <= 0.0 {
            return Err("max_deviation must be > 0.0".into());
        }
        if !(0.0..=1.0).contains(&self.tolerance_ratio) {
            return Err("tolerance_ratio must be between 0.0 and 1.0".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let cfg = ZHCConsensusConfig::default();
        assert_eq!(cfg.min_nodes, 5);
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn test_min_nodes_validation() {
        let mut cfg = ZHCConsensusConfig::default();
        cfg.min_nodes = 1;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn test_tolerance_ratio_validation() {
        let mut cfg = ZHCConsensusConfig::default();
        cfg.tolerance_ratio = 1.5;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn test_serialize_roundtrip() {
        let cfg = ZHCConsensusConfig::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let deserialized: ZHCConsensusConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(cfg.min_nodes, deserialized.min_nodes);
        assert!((cfg.max_deviation - deserialized.max_deviation).abs() < 1e-10);
    }
}
