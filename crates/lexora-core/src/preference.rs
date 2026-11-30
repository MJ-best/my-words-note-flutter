use crate::error::{LexoraError, Result};
use crate::model::UserPreference;
use crate::storage::{now_iso, Storage};
use uuid::Uuid;

/// Sets or updates an interpreter's personal preferred translation for a concept (FR-06).
/// Official/verified pack translations and document sources are NEVER overwritten.
pub fn set_preferred_translation(
    storage: &Storage,
    node_id: &str,
    language: &str,
    preferred_text: &str,
    domain: Option<&str>,
    situation: Option<&str>,
    note: Option<&str>,
) -> Result<UserPreference> {
    let trimmed = preferred_text.trim();
    if trimmed.is_empty() {
        return Err(LexoraError::InvalidInput(
            "preferred translation cannot be empty".into(),
        ));
    }

    if storage.get_node(node_id)?.is_none() {
        return Err(LexoraError::NotFound(format!("concept node {node_id}")));
    }

    let pref = UserPreference {
        id: Uuid::new_v4().to_string(),
        node_id: node_id.to_string(),
        language: language.trim().to_lowercase(),
        preferred_text: trimmed.to_string(),
        domain: domain.unwrap_or("").trim().to_string(),
        situation: situation.unwrap_or("").trim().to_string(),
        note: note.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
        updated_at: now_iso(),
    };

    storage.upsert_user_preference(&pref)?;
    Ok(pref)
}

pub fn clear_preferred_translation(
    storage: &Storage,
    node_id: &str,
    language: &str,
    domain: Option<&str>,
    situation: Option<&str>,
) -> Result<usize> {
    storage.delete_user_preference(
        node_id,
        &language.trim().to_lowercase(),
        domain.unwrap_or("").trim(),
        situation.unwrap_or("").trim(),
    )
}
