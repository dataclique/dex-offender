//! Paradigm CTF 2023 challenges on the alloy core.
//!
//! Challenges are deployed as their set_up is implemented. `None` fields
//! mean the challenge is known but not yet deployable (needs helper
//! contracts, mainnet fork, or different completion check).

pub mod black_sheep;
pub mod cosmic_radiation;
pub mod dai_plus_plus;
pub mod dodont;
pub mod dragon_tyrant;
pub mod dropper;
pub mod enterprise_blockchain;
pub mod free_real_estate;
pub mod grains_of_sand;
pub mod hello_world;
pub mod hopping_into_place;
pub mod one_hundred_percent;
pub mod skill_based_game;
pub mod suspicious_charity;

use crate::{Level as _, Roles};

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Paradigm2023 {
    pub hello_world: hello_world::Target,
    pub cosmic_radiation: cosmic_radiation::Target,
    /// Requires a mainnet fork (reads hardcoded mainnet token addresses)
    pub grains_of_sand: Option<grains_of_sand::Target>,
    /// Deploys the Huff bank from recorded initcode, so a failed deployment
    /// falls back to None like the other locally deployable levels.
    pub black_sheep: Option<black_sheep::Target>,
    /// Needs SystemConfiguration helper deployed first
    pub dai_plus_plus: Option<dai_plus_plus::Target>,
    /// Requires a mainnet fork (clones the canonical DVM template)
    pub dodont: Option<dodont::Target>,
    /// Needs Factory + ItemShop + NFT helpers deployed first
    pub dragon_tyrant: Option<dragon_tyrant::Target>,
    /// Uses getScore() instead of isSolved()
    pub dropper: Option<dropper::Target>,
    /// Needs Bridge + FlagToken helpers deployed first
    pub enterprise_blockchain: Option<enterprise_blockchain::Target>,
    /// Needs MerkleDistributor helper deployed first
    pub free_real_estate: Option<free_real_estate::Target>,
    /// Requires a mainnet fork (the canonical bridge)
    pub hopping_into_place: Option<hopping_into_place::Target>,
    /// Needs Split helper deployed first
    pub one_hundred_percent: Option<one_hundred_percent::Target>,
    /// Requires a mainnet fork (the canonical blackjack contract)
    pub skill_based_game: Option<skill_based_game::Target>,
    /// Needs Router helper deployed first
    pub suspicious_charity: Option<suspicious_charity::Target>,
}

pub async fn set_up_paradigm_2023(roles: &Roles) -> eyre::Result<Paradigm2023> {
    println!("Deploying Paradigm CTF 2023 challenges...");
    let hello_world = hello_world::Target::set_up(roles).await?;
    let cosmic_radiation = cosmic_radiation::Target::set_up(roles).await?;

    // Locally deployable set_ups; failures fall back to None so one
    // broken challenge never blocks the whole deployment.
    let dragon_tyrant = dragon_tyrant::Target::set_up(roles).await.ok();
    let dropper = dropper::Target::set_up(roles).await.ok();
    let enterprise_blockchain =
        enterprise_blockchain::Target::set_up(roles).await.ok();
    let free_real_estate = free_real_estate::Target::set_up(roles).await.ok();
    let one_hundred_percent =
        one_hundred_percent::Target::set_up(roles).await.ok();
    let suspicious_charity =
        suspicious_charity::Target::set_up(roles).await.ok();
    let dai_plus_plus = dai_plus_plus::Target::set_up(roles).await.ok();
    let black_sheep = black_sheep::Target::set_up(roles).await.ok();

    // Fork-blocked (see field docs): grains_of_sand, dodont,
    // hopping_into_place, skill_based_game.
    Ok(Paradigm2023 {
        hello_world,
        cosmic_radiation,
        grains_of_sand: None,
        black_sheep,
        dai_plus_plus,
        dodont: None,
        dragon_tyrant,
        dropper,
        enterprise_blockchain,
        free_real_estate,
        hopping_into_place: None,
        one_hundred_percent,
        skill_based_game: None,
        suspicious_charity,
    })
}
