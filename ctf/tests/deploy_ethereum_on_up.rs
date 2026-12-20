//! `devenv up` redeploys the Ethereum levels from scratch before the practice
//! Anvil loads its state. The startup script is exercised against a stub
//! `cargo` so the suite never starts a chain or reaches the network.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

const DEFAULT_FORK_URL: &str = "https://eth-mainnet.public.blastapi.io";

struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir()
            .join(format!("dex-offender-{name}-{}", std::process::id()));
        let bin = root.join("bin");
        std::fs::create_dir_all(&bin)
            .expect("create the sandbox bin directory");
        // The stub records what the real deployment would have seen.
        std::fs::write(
            bin.join("cargo"),
            "#!/bin/sh\necho \"fork=$FORK_URL state=$([ -f state.json ] && echo present || echo absent) args=$*\" >> \"$SANDBOX_LOG\"\n",
        )
        .expect("write the stub cargo");
        let mut permissions = std::fs::metadata(bin.join("cargo"))
            .expect("stat the stub cargo")
            .permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(bin.join("cargo"), permissions)
            .expect("make the stub cargo executable");
        Self { root }
    }

    /// Run the startup script with the stub `cargo` first on `PATH`.
    fn run(&self, fork_url: Option<&str>) -> String {
        let log = self.root.join("deploy.log");
        let inherited = std::env::var_os("PATH").unwrap_or_default();
        let inherited = std::env::split_paths(&inherited);
        let path = std::iter::once(self.root.join("bin")).chain(inherited);
        let path = std::env::join_paths(path).expect("build the sandbox PATH");
        let mut command = Command::new("nu");
        command
            .arg(script_path())
            .current_dir(&self.root)
            .env("PATH", path)
            .env("SANDBOX_LOG", &log)
            .env_remove("FORK_URL")
            .env_remove("FORK_BLOCK");
        if let Some(fork_url) = fork_url {
            command.env("FORK_URL", fork_url);
        }
        let output = command.output().expect("run the startup script with nu");
        assert!(
            output.status.success(),
            "startup script failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        std::fs::read_to_string(&log)
            .expect("the stub cargo records one invocation")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn script_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("scripts")
        .join("deploy-ethereum-on-up.nu")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("locate the repository root")
}

#[test]
fn startup_deploys_to_a_fresh_state_with_the_public_fork() {
    let sandbox = Sandbox::new("default-fork");
    std::fs::write(sandbox.root.join("state.json"), "{}")
        .expect("seed a stale chain state");

    let recorded = sandbox.run(None);

    assert_eq!(
        recorded,
        format!(
            "fork={DEFAULT_FORK_URL} state=absent args=run --locked -p ctf --bin deploy_levels -- ethereum\n"
        ),
        "the stale state must be gone and the public fork used before deploying"
    );
}

#[test]
fn startup_keeps_an_explicit_fork_override() {
    let sandbox = Sandbox::new("explicit-fork");

    let recorded = sandbox.run(Some("https://example.invalid/rpc"));

    assert!(
        recorded.starts_with(
            "fork=https://example.invalid/rpc state=absent args=run "
        ),
        "an explicit FORK_URL must win over the public default: {recorded}"
    );
}

#[test]
fn anvil_waits_for_the_ethereum_deployment() {
    let flake = std::fs::read_to_string(repo_root().join("flake.nix"))
        .expect("read flake.nix");

    assert!(
        flake.contains(
            "after = [ \"devenv:processes:deploy-ethereum@completed\" ];"
        ),
        "the practice Anvil must start only after the Ethereum deployment completes"
    );
    assert!(
        flake.contains("exec = \"nu ${./scripts/deploy-ethereum-on-up.nu}\";"),
        "the deployment process must run the startup script"
    );
    for process in ["deploy-ethereum", "deploy-solana", "deploy-sui"] {
        let definition =
            flake.split(&format!("\"{process}\" = {{")).nth(1).unwrap_or_else(
                || panic!("flake.nix must define the {process} process"),
            );
        let body =
            definition.split("};").next().expect("the process body ends");
        assert!(
            body.contains("restart.on = \"never\";"),
            "{process} must run once so its first error stays visible"
        );
    }
}

/// Run a startup script with a stub `cargo` that records nothing and exits
/// with `code`; returns the script's exit status and stderr.
fn run_with_failing_deploy(code: i32) -> (std::process::ExitStatus, String) {
    let sandbox = Sandbox::new(&format!("failing-{code}"));
    std::fs::write(
        sandbox.root.join("bin/cargo"),
        format!("#!/bin/sh\nexit {code}\n"),
    )
    .expect("replace the stub with a failing deploy");
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let inherited = std::env::split_paths(&inherited);
    let path = std::iter::once(sandbox.root.join("bin")).chain(inherited);
    let path = std::env::join_paths(path).expect("build the sandbox PATH");
    let output = Command::new("nu")
        .arg(script_path())
        .current_dir(&sandbox.root)
        .env("PATH", path)
        .env_remove("FORK_URL")
        .output()
        .expect("run the startup script with nu");
    (output.status, String::from_utf8_lossy(&output.stderr).into_owned())
}

#[test]
fn a_failed_ethereum_deployment_exits_with_cargos_code() {
    let (status, stderr) = run_with_failing_deploy(3);

    assert_eq!(status.code(), Some(3), "the deployment's exit code is kept");
    assert!(stderr.is_empty(), "nothing is appended after cargo's own error");
}

#[test]
fn an_unknown_chain_is_rejected_before_waiting_for_any_node() {
    let output = Command::new("nu")
        .arg(repo_root().join("scripts/deploy-on-up.nu"))
        .arg("ethereum")
        .output()
        .expect("run the per-chain startup script with nu");

    assert!(!output.status.success(), "an unknown chain must fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("unknown chain 'ethereum'"),
        "the error must name the rejected chain: {stderr}"
    );
}
