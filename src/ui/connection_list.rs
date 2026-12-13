use super::types::ConnectionItem;
use crate::app::SharedState;

/// Build the connection item list from the profile store.
pub fn build_connection_items(state: &SharedState, filter: &str) -> Vec<ConnectionItem> {
    let store = state.profile_store.lock().unwrap();
    let filter = filter.trim().to_ascii_lowercase();
    store
        .profiles
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            if filter.is_empty() {
                return true;
            }

            let name = p.name.to_ascii_lowercase();
            let subtitle = format!("{}@{}:{}", p.username, p.hostname, p.port).to_ascii_lowercase();
            name.contains(&filter) || subtitle.contains(&filter)
        })
        .map(|(idx, p)| ConnectionItem {
            name: p.name.clone(),
            subtitle: format!("{}@{}:{}", p.username, p.hostname, p.port),
            index: idx as i32,
        })
        .collect()
}

