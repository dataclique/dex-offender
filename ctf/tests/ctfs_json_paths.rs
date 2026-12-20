//! The practice runner reads the saved board from the working directory or,
//! from the crate directory, one level up. These tests build the checkout
//! layout they need under the system temp dir, so they run the same way in
//! a fresh clone as in a deployed one. Loading a real, deployed board from
//! both directories is covered by the `deploy_levels` test, which deploys
//! one.

use ctf::CTFs;
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "dex-offender-board-paths-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ctf"))
        .expect("create the scratch checkout");
    dir
}

#[test]
fn the_board_is_found_in_the_working_directory_or_one_level_up() {
    let checkout = scratch("found");
    let board = checkout.join("ctfs.json");
    std::fs::write(&board, "not a board").expect("write a board file");

    let found = |dir: &Path| {
        CTFs::board_path(dir)
            .map(|found| found.canonicalize().expect("the found board exists"))
    };
    let expected =
        Some(board.canonicalize().expect("the written board exists"));
    assert_eq!(
        found(&checkout),
        expected,
        "running from the repository root finds the board"
    );
    assert_eq!(
        found(&checkout.join("ctf")),
        expected,
        "running from the crate directory finds the board one level up"
    );
    assert!(
        found(&checkout.join("ctf").join("src")).is_none(),
        "deeper directories do not search further up"
    );

    std::fs::remove_dir_all(&checkout).expect("clean the scratch checkout");
}

#[test]
fn a_checkout_without_a_board_reports_the_file_and_the_fix() {
    let checkout = scratch("missing");

    assert!(
        CTFs::board_path(&checkout).is_none(),
        "no board means no path, never a made-up one"
    );
    assert!(
        CTFs::board_path(Path::new("/definitely/not/a/checkout")).is_none()
    );

    let error = CTFs::load_from(&checkout)
        .expect_err("a checkout without a board cannot load one")
        .to_string();
    assert!(
        error.contains("ctfs.json"),
        "the error must name the board file: {error}"
    );
    assert!(
        error.contains("deploy_levels"),
        "the error must say how to get a board: {error}"
    );
    assert!(
        !checkout.join("ctfs.json").exists(),
        "loading never writes a board"
    );

    std::fs::remove_dir_all(&checkout).expect("clean the scratch checkout");
}
