//! Policy simulation engine

use serde::{Deserialize, Serialize};

/// Simulates policy execution deterministically
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicySimulator {
    /// Simulator identifier
    pub id: String,
    /// Policy rules
    pub rules: Vec<PolicyRule>,
}

/// A single policy rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    /// Rule identifier
    pub id: String,
    /// Rule condition
    pub condition: String,
    /// Rule action
    pub action: String,
}

impl PolicySimulator {
    /// Create a new policy simulator
    pub fn new(id: String) -> Self {
        Self {
            id,
            rules: Vec::new(),
        }
    }

    /// Add a rule to the simulator
    pub fn add_rule(&mut self, rule: PolicyRule) {
        self.rules.push(rule);
    }

    /// Simulate policy execution
    pub fn simulate(&self, state: &str) -> Vec<String> {
        self.rules
            .iter()
            .filter(|rule| rule.condition.contains(state))
            .map(|rule| rule.action.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_policy_simulator_creation() {
        let sim = PolicySimulator::new("ps1".to_string());
        assert_eq!(sim.rules.len(), 0);
    }

    #[test]
    fn test_add_rule() {
        let mut sim = PolicySimulator::new("ps1".to_string());
        let rule = PolicyRule {
            id: "r1".to_string(),
            condition: "state_active".to_string(),
            action: "proceed".to_string(),
        };
        sim.add_rule(rule);
        assert_eq!(sim.rules.len(), 1);
    }
}