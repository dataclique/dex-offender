//! The practice runner reads the saved board from the repository root or,
//! from the crate directory, one level up. This test binary runs in its own
//! process, so switching its working directory cannot interfere with other
//! integration tests. It needs a deployed board: run
//! `cargo run -p ctf --bin deploy_levels -- ethereum` first. Without one it
//! fails; it never reports a pass for an untested path.

use std::{env, path::Path};

fn load_from(dir: &Path) -> eyre::Result<()> {
    let previous = env::current_dir()?;
    env::set_current_dir(dir)?;
    let result = ctf::CTFs::from_file();
    env::set_current_dir(previous)?;
    result?;
    Ok(())
}

#[test]
fn loads_board_from_repository_root_and_crate_dir() -> eyre::Result<()> {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = crate_dir.parent().unwrap();
    eyre::ensure!(
        root.join("ctfs.json").is_file(),
        "no board at {}; run cargo run -p ctf --bin deploy_levels -- ethereum first",
        root.join("ctfs.json").display()
    );
    load_from(root)?;
    load_from(crate_dir)
}
