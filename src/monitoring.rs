//! Drift monitoring and detection

use serde::{Deserialize, Serialize};

/// Monitors drift in system state and policies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftMonitor {
    /// Monitor identifier
    pub id: String,
    /// Current drift score (0.0 to 1.0)
    pub drift_score: f64,
    /// Is monitoring active
    pub active: bool,
}

impl DriftMonitor {
    /// Create a new drift monitor
    pub fn new(id: String) -> Self {
        Self {
            id,
            drift_score: 0.0,
            active: true,
        }
    }

    /// Update drift score based on observations
    pub fn update_drift(&mut self, new_score: f64) {
        self.drift_score = new_score.clamp(0.0, 1.0);
    }

    /// Check if drift exceeds threshold
    pub fn exceeds_threshold(&self, threshold: f64) -> bool {
        self.drift_score > threshold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drift_monitor_creation() {
        let monitor = DriftMonitor::new("dm1".to_string());
        assert_eq!(monitor.drift_score, 0.0);
        assert!(monitor.active);
    }

    #[test]
    fn test_drift_score_update() {
        let mut monitor = DriftMonitor::new("dm1".to_string());
        monitor.update_drift(0.5);
        assert_eq!(monitor.drift_score, 0.5);
    }
}
