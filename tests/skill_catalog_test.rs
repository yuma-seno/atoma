//! The skills this repository ships, loaded the way a run loads them.
//!
//! The catalog is what the system prompt lists and what `load_skill` accepts, so a skill
//! that stops being found here is one no run can load. It is asserted against the real
//! tree rather than a fixture: a fixture cannot be wrong in the way a moved file or a
//! `name:` left as a path is wrong, and this is the one place in the repository where the
//! layout `<category>/<skill-name>/SKILL.md` (https://agentskills.io/specification) is
//! checked as a whole.

use std::path::Path;

#[test]
fn the_repositorys_skills_load_under_their_leaf_names() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/atomaton/skills");
    let catalog = atoma::infra::persistence::skill::load(&root).expect("the shipped skills load");

    let names: Vec<String> = catalog
        .metadata()
        .into_iter()
        .map(|metadata| metadata.name)
        .collect();
    let mut on_disk = Vec::new();
    collect_leaf_names(&root, &mut on_disk);
    on_disk.sort();

    assert!(!on_disk.is_empty(), "no SKILL.md found under {root:?}");
    let mut unique = on_disk.clone();
    unique.dedup();
    assert_eq!(unique, on_disk, "two skills share a leaf name");
    assert_eq!(
        names, on_disk,
        "the loader skipped a skill, or found one that is not on disk"
    );
}

/// Every directory holding a `SKILL.md`, by leaf name. Like the loader, it does not
/// descend into a skill, so a skill's resources are never read as skills.
fn collect_leaf_names(directory: &Path, names: &mut Vec<String>) {
    if directory.join("SKILL.md").is_file() {
        names.push(
            directory
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
        return;
    }
    for entry in std::fs::read_dir(directory).expect("the skills tree is readable") {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_leaf_names(&path, names);
        }
    }
}
