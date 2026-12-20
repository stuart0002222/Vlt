use std::path::Path;

use anyhow::{Context, Result};

/// Folders Vlt keeps under the data directory. See "Data model and storage" in the plan.
const DATA_SUBDIRS: &[&str] = &["documents", "projects", "objects", "inbox"];

/// Creates the data and state folders if they don't exist yet.
pub fn ensure_layout(data_dir: &Path, state_dir: &Path) -> Result<()> {
    for sub in DATA_SUBDIRS {
        let dir = data_dir.join(sub);
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("could not create {}", dir.display()))?;
    }
    std::fs::create_dir_all(state_dir)
        .with_context(|| format!("could not create {}", state_dir.display()))?;
    Ok(())
}
