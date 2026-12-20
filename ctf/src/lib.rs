pub mod anvil;
pub mod ethereum;
pub mod level;
pub mod roles;
pub mod solana;
#[cfg(feature = "sui")]
pub mod sui;
pub mod uniswap;
pub use level::*;
pub use roles::*;

use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

use alloy::primitives::U256;
use eyre::WrapErr as _;
use serde_json::{Map, Value};

pub fn to_ether(amount: u64) -> U256 {
    U256::from(amount) * U256::from(10).pow(U256::from(18))
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CTFs {
    pub ethereum: ethereum::Ethereum,
    #[cfg(feature = "sui")]
    #[serde(default)]
    pub sui: sui::SuiBoard,
}

impl CTFs {
    pub fn from_file() -> eyre::Result<Self> {
        Self::load_from(&std::env::current_dir()?)
    }

    /// Load the saved board for a process working in `dir`: the board sits
    /// either in `dir` itself (running from the repository root) or one
    /// level up (running from the crate directory).
    pub fn load_from(dir: &Path) -> eyre::Result<Self> {
        let path = Self::board_path(dir).ok_or_else(|| {
            eyre::eyre!(
                "no ctfs.json in {} or one level up; deploy the levels first with: cargo run -p ctf --bin deploy_levels",
                dir.display()
            )
        })?;
        let ctf_json = std::fs::read_to_string(&path)
            .wrap_err_with(|| format!("read board {}", path.display()))?;
        serde_json::from_str(&ctf_json)
            .wrap_err_with(|| format!("parse board {}", path.display()))
    }

    /// Where the saved board for a process working in `dir` lives, if any.
    /// Only `dir` and its parent are looked at.
    pub fn board_path(dir: &Path) -> Option<PathBuf> {
        [dir.to_path_buf(), dir.join("..")]
            .into_iter()
            .map(|candidate| candidate.join("ctfs.json"))
            .find(|candidate| candidate.is_file())
    }

    /// Replace the Ethereum deployment in the shared board, keeping other
    /// chains' deployments intact.
    pub fn save_ethereum(
        path: &Path,
        ethereum: &ethereum::Ethereum,
    ) -> eyre::Result<()> {
        save_board_section(path, "ethereum", serde_json::to_value(ethereum)?)
    }
}

fn save_board_section(
    path: &Path,
    section: &str,
    value: Value,
) -> eyre::Result<()> {
    let mut board: Map<String, Value> = match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).wrap_err_with(|| {
            format!("parse existing board {}", path.display())
        })?,
        Err(error) if error.kind() == ErrorKind::NotFound => Map::new(),
        Err(error) => {
            return Err(error).wrap_err_with(|| {
                format!("read existing board {}", path.display())
            });
        }
    };
    board.insert(section.to_owned(), value);

    let parent = path.parent().filter(|dir| !dir.as_os_str().is_empty());
    let mut file =
        tempfile::NamedTempFile::new_in(parent.unwrap_or(Path::new(".")))
            .wrap_err_with(|| {
                format!("create temporary board for {}", path.display())
            })?;
    serde_json::to_writer_pretty(&mut file, &board)
        .wrap_err_with(|| format!("write board {}", path.display()))?;
    file.persist(path)
        .map_err(|error| error.error)
        .wrap_err_with(|| format!("publish board {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod board_tests {
    use super::save_board_section;
    use serde_json::{Value, json};

    #[test]
    fn ethereum_redeploy_preserves_sui_and_unknown_sections() -> eyre::Result<()>
    {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("ctfs.json");
        let initial = json!({
            "ethereum": {"old": true},
            "sui": {"smoke": {"package": "0x1"}},
            "extra": [42]
        });
        std::fs::write(&path, serde_json::to_vec(&initial)?)?;

        let ethereum = json!({"new": true});
        save_board_section(&path, "ethereum", ethereum.clone())?;
        let board: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        assert_eq!(board["ethereum"], ethereum);
        assert_eq!(board["sui"], initial["sui"]);
        assert_eq!(board["extra"], initial["extra"]);
        Ok(())
    }

    #[test]
    fn non_object_board_is_not_replaced() -> eyre::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("ctfs.json");
        std::fs::write(&path, "[]")?;

        assert!(save_board_section(&path, "ethereum", json!({})).is_err());
        assert_eq!(std::fs::read_to_string(path)?, "[]");
        Ok(())
    }
}
