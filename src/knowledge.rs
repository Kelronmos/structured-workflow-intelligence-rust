//! Knowledge object representation and operations

use serde::{Deserialize, Serialize};

/// A knowledge object in the SWI system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeObject {
    /// Unique identifier
    pub id: String,
    /// Object type
    pub kind: String,
    /// Metadata
    pub metadata: serde_json::Value,
}

impl KnowledgeObject {
    /// Create a new knowledge object
    pub fn new(id: String, kind: String) -> Self {
        Self {
            id,
            kind,
            metadata: serde_json::json!({}),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_knowledge_object() {
        let obj = KnowledgeObject::new("ko1".to_string(), "policy".to_string());
        assert_eq!(obj.id, "ko1");
        assert_eq!(obj.kind, "policy");
    }
}
