//! `devenv up` starts each practice chain and deploys its levels onto it.
//! The startup scripts are exercised against stub `cargo` and `anvil`
//! binaries so the suite never starts a chain or reaches the network.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const DEFAULT_FORK_URL: &str = "https://eth-mainnet.public.blastapi.io";

/// A scratch directory with a `bin` holding recording stubs.
struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir()
            .join(format!("dex-offender-{name}-{}", std::process::id()));
        std::fs::create_dir_all(root.join("bin")).expect("create the sandbox");
        Self { root }
    }

    /// Install an executable stub `program` that appends `$*` to the log.
    fn stub(&self, program: &str) {
        let path = self.root.join("bin").join(program);
        std::fs::write(
            &path,
            format!("#!/bin/sh\necho \"{program} $*\" >> \"$SANDBOX_LOG\"\n"),
        )
        .expect("write the stub");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .expect("make the stub executable");
    }

    /// Run `script` with the stubs first on `PATH` and only `env` set from
    /// the fork variables.
    fn run(&self, script: &Path, env: &[(&str, &str)]) -> Output {
        let log = self.root.join("deploy.log");
        let inherited = std::env::var_os("PATH").unwrap_or_default();
        let inherited = std::env::split_paths(&inherited);
        let path = std::iter::once(self.root.join("bin")).chain(inherited);
        let path = std::env::join_paths(path).expect("build the sandbox PATH");
        let mut command = Command::new("nu");
        command
            .arg(script)
            .current_dir(&self.root)
            .env("PATH", path)
            .env("SANDBOX_LOG", &log)
            .env_remove("FORK_URL")
            .env_remove("FORK_BLOCK");
        for (key, value) in env {
            command.env(key, value);
        }
        command.output().expect("run the startup script with nu")
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.root.join("deploy.log"))
            .expect("the stubs record their invocations")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn scripts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("scripts")
}

fn flake() -> String {
    std::fs::read_to_string(scripts().join("../flake.nix"))
        .expect("read flake.nix")
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "startup script failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn anvil_starts_on_a_fresh_fork_through_the_public_endpoint() {
    let sandbox = Sandbox::new("anvil-default-fork");
    sandbox.stub("anvil");

    let output = sandbox.run(&scripts().join("anvil-on-up.nu"), &[]);
    assert_success(&output);

    assert_eq!(
        sandbox.log(),
        format!(
            "anvil --host 127.0.0.1 --code-size-limit 50000 --fork-url {DEFAULT_FORK_URL} --hardfork cancun\n"
        ),
        "no saved state, the public fork, and no pinned block by default"
    );
}

#[test]
fn anvil_keeps_an_explicit_fork_and_block() {
    let sandbox = Sandbox::new("anvil-explicit-fork");
    sandbox.stub("anvil");

    let output = sandbox.run(
        &scripts().join("anvil-on-up.nu"),
        &[("FORK_URL", "https://example.invalid/rpc"), ("FORK_BLOCK", "123")],
    );
    assert_success(&output);

    assert_eq!(
        sandbox.log(),
        "anvil --host 127.0.0.1 --code-size-limit 50000 --fork-url https://example.invalid/rpc --hardfork cancun --fork-block-number 123\n"
    );
}

#[test]
fn an_unknown_chain_is_rejected_before_waiting_for_any_node() {
    let output = Command::new("nu")
        .arg(scripts().join("deploy-on-up.nu"))
        .arg("cardano")
        .output()
        .expect("run the per-chain startup script with nu");

    assert!(!output.status.success(), "an unknown chain must fail");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("unknown chain 'cardano'"),
        "the error must reach the process log, which carries stdout: {stdout}"
    );
}

#[test]
fn surfpool_gets_its_state_directory_before_it_starts() {
    let sandbox = Sandbox::new("surfpool");
    sandbox.stub("surfpool");

    let output = sandbox.run(&scripts().join("surfpool-on-up.nu"), &[]);
    assert_success(&output);

    assert!(
        sandbox.root.join(".solana").is_dir(),
        "a fresh checkout has no .solana; Surfpool cannot create its database there"
    );
    assert_eq!(
        sandbox.log(),
        "surfpool start --offline --no-deploy --no-tui --no-studio --host 127.0.0.1 --port 8899 --ws-port 8900 --db .solana/surfpool --surfnet-id dex-offender\n"
    );
}

#[test]
fn every_chain_has_its_own_single_shot_deployment() {
    let flake = flake();
    assert!(
        flake.contains("anvil.exec = \"nu ${./scripts/anvil-on-up.nu}\";"),
        "the practice Anvil must run the startup script"
    );
    assert!(
        !flake.contains("--state"),
        "the practice Anvil must not load a saved state"
    );
    assert!(
        flake
            .contains("surfpool.exec = \"nu ${./scripts/surfpool-on-up.nu}\";"),
        "Surfpool must run the startup script"
    );
    for (process, chain) in [
        ("deploy-ethereum", "ethereum"),
        ("deploy-solana", "solana"),
        ("deploy-sui", "sui"),
    ] {
        let definition =
            flake.split(&format!("\"{process}\" = {{")).nth(1).unwrap_or_else(
                || panic!("flake.nix must define the {process} process"),
            );
        let body =
            definition.split("};").next().expect("the process body ends");
        assert!(
            body.contains(&format!(
                "exec = \"nu ${{./scripts/deploy-on-up.nu}} {chain}\";"
            )),
            "{process} must deploy {chain}"
        );
        assert!(
            body.contains("restart.on = \"never\";"),
            "{process} must run once so its first error stays visible"
        );
    }
}
