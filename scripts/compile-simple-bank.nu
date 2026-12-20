# Recompiles the Black Sheep SimpleBank helper from upstream Huff source and
# rewrites ctf/artifacts/paradigm_2023/simple_bank_initcode.hex. Upstream
# compiles this contract at deploy time through foundry-huff, which needs a
# Huff compiler; the flake ships none, so the harness deploys the recorded
# initcode instead. Run this after bumping the paradigm-ctf-2023 submodule
# and commit the result together with the submodule change.
#
# Needs `huffc` on PATH. It is not in nixpkgs; build it once into .tmp with:
#
#   cargo install --git https://github.com/huff-language/huff-rs huff_cli \
#     --root .tmp/huffc/bin
#
# Run from the dev shell: nu scripts/compile-simple-bank.nu

const source = "lib/paradigm-ctf-2023/black-sheep/challenge/project/src/SimpleBank.huff"
const out_dir = ".tmp/huffc/artifacts"
const target = "ctf/artifacts/paradigm_2023/simple_bank_initcode.hex"

def main [--huffc: string = "huffc"] {
  let result = (^$huffc -a -d $out_dir $source | complete)
  if $result.exit_code != 0 {
    error make { msg: $"huffc failed: ($result.stderr)" }
  }
  let artifact = (
    glob $"($out_dir)/**/SIMPLEBANK.HUFF.json" | first
    | open --raw | from json
  )
  let initcode = ($artifact.bytecode | str trim)
  if ($initcode | str length) == 0 {
    error make { msg: "huffc produced no bytecode" }
  }
  $initcode | save --force $target
  print $"wrote ($target): (($initcode | str length) / 2) bytes of initcode"
}
