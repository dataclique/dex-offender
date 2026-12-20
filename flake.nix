{
  inputs = {
    devenv.url = "github:cachix/devenv";
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    foundry = {
      url = "github:shazow/foundry.nix/monthly";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      fenix,
      foundry,
      devenv,
    }@inputs:
    flake-utils.lib.eachSystem [ "aarch64-darwin" "aarch64-linux" "x86_64-linux" ] (
      system:
      let
        pkgs = import nixpkgs { inherit system; };
        # The prebuilt foundry binaries link libudev on Linux, which
        # foundry-bin's autoPatchelf search path does not provide; supply
        # it so the package builds on Linux runners.
        foundry-pkg = (foundry.defaultPackage.${system}).overrideAttrs (old: {
          buildInputs =
            (old.buildInputs or [ ])
            ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.systemdMinimal ];
        });
        forge = "${foundry-pkg}/bin/forge";
        channel = fenix.packages.${system}.stable;

        # Official sui CLI from the MystenLabs release binaries, same
        # packaging as dataclique/nth (per-system sha256 pins). Candidate
        # for extraction into a shared dataclique/sui.nix flake input.
        suiPkg =
          let
            baseUrl = "https://github.com/MystenLabs/sui/releases/download";
            version = "v1.76.1";
            assets = {
              aarch64-darwin = {
                suffix = "macos-arm64";
                hash = "sha256-/F5Gh1AbdRLu1q07PLwe8ls8loJqyyhOPGwHdp+00Ms=";
              };
              aarch64-linux = {
                suffix = "ubuntu-aarch64";
                hash = "sha256-exjWtHfSoQM3XD+d8nYh8epiWdmNO7aPmAiGNfAg3Y8=";
              };
              x86_64-linux = {
                suffix = "ubuntu-x86_64";
                hash = "sha256-uKgmoJiKGnIfrGZ/4T00Azw7AAPw45cH4yXMnTU2jvM=";
              };
            };
            asset = assets.${system} or (throw "sui ${version} has no prebuilt binary for ${system}");
          in
          pkgs.stdenv.mkDerivation {
            name = "sui";
            src = pkgs.fetchzip {
              url = "${baseUrl}/testnet-${version}/sui-testnet-${version}-${asset.suffix}.tgz";
              inherit (asset) hash;
              stripRoot = false;
            };
            installPhase = ''
              mkdir -p $out/bin
              cp -v sui $out/bin
            '';
          };
      in
      {
        packages.sui = suiPkg;

        devShells.default = devenv.lib.mkShell {
          inherit inputs pkgs;

          modules = [
            {
              packages = [
                pkgs.solc
                # Clang on Darwin preserves the unwind tables GCC loses.
                pkgs.stdenv.cc
                pkgs.cargo-watch
                foundry-pkg
                pkgs.go-ethereum
                pkgs.nushell
                pkgs.deno
                pkgs.taplo
                pkgs.solana-cli
                pkgs.surfpool
                suiPkg
              ]
              ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isDarwin [ pkgs.libiconv ];

              # dotenv is CLI-only in current devenv; never auto-load secrets here.
              env.FOUNDRY_DISABLE_NIGHTLY_WARNING = "1";

              difftastic.enable = true;

              # https://devenv.sh/languages/
              languages.nix.enable = true;
              languages.rust = {
                enable = true;
                toolchainPackage = channel.toolchain;
              };

              # Alloy sol! reads the upstream projects' out/ artifacts directly.
              # Build them with nu scripts/build-contracts.nu; root forge build
              # compiles attack helpers. No copied ABI directory or forge bind.

              scripts.watch-levels.exec = ''
                set -e
                track="$1"
                features=""
                case "$track" in
                  ethereum|solana) ;;
                  sui) features="--features sui" ;;
                  *)
                    echo "usage: watch-levels <ethereum|solana|sui>" >&2
                    exit 1
                    ;;
                esac
                cd "$(git -c core.fsmonitor=false rev-parse --show-toplevel)"
                cargo watch --poll --no-vcs-ignores --no-dot-ignores \
                  -w attack/src -w ctf/src \
                  -w Cargo.toml -w attack/Cargo.toml -w ctf/Cargo.toml \
                  -x "run $features -- --track $track"
              '';

              scripts.deploy-levels.exec = ''
                if [ -f state.json ]; then
                  rm -v state.json
                fi
                cargo run -p ctf --bin deploy_levels
              '';

              # https://devenv.sh/processes/ — `devenv up` starts the
              # practice chains and runs one idempotent level deployment
              # per chain once that chain's RPC answers. Ethereum is the
              # exception: it is redeployed from scratch before Anvil loads
              # state.json, so every start resets the fork and solved
              # Ethereum levels. Each deployment runs once: a failure stays
              # visible in its own log instead of being replayed.
              processes = {
                anvil = {
                  exec = "anvil --state state.json --code-size-limit 50000";
                  after = [ "devenv:processes:deploy-ethereum@completed" ];
                };

                # One-shot processes: they complete and stay Completed —
                # do NOT set availability.exit_on_end here, that shuts the
                # whole project down when the process ends.
                "deploy-ethereum" = {
                  exec = "nu ${./scripts/deploy-ethereum-on-up.nu}";
                  restart.on = "never";
                };

                # One-time genesis under .sui (pre-funds the persisted
                # offender), then the network in the foreground. State,
                # solved levels and the identity survive `devenv up`.
                sui-localnet.exec = "nu ${./scripts/sui-persistent.nu}";

                surfpool.exec = pkgs.lib.concatStringsSep " " [
                  "surfpool start --offline --no-deploy --no-tui --no-studio"
                  "--host 127.0.0.1 --port 8899 --ws-port 8900"
                  "--db .solana/surfpool --surfnet-id dex-offender"
                ];

                "deploy-solana" = {
                  exec = "nu ${./scripts/deploy-on-up.nu} solana";
                  restart.on = "never";
                };

                "deploy-sui" = {
                  exec = "nu ${./scripts/deploy-on-up.nu} sui";
                  restart.on = "never";
                };
              };
              # https://devenv.sh/pre-commit-hooks/
              git-hooks.hooks = {
                nixfmt = {
                  enable = true;
                  fail_fast = true;
                  package = pkgs.nixfmt;
                  excludes = [ "^lib/" ];
                };
                rustfmt = {
                  enable = true;
                  packageOverrides = { inherit (channel) cargo rustfmt; };
                  excludes = [ "^lib/" ];
                };
                taplo = {
                  enable = true;
                  excludes = [ "^lib/" ];
                };
                denofmt = {
                  enable = true;
                  files = "\\.md$";
                  excludes = [ "^lib/" ];
                };
              };
            }
          ];
        };
      }
    );
}
