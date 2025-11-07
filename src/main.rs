use anyhow::Result;
pub use optimize::{BYE_ID, Pairing};
pub use out::{Game, Player, Tournament};
use serde::Deserialize;

mod optimize;
mod out;
mod playtak;

pub type Series = Vec<Pairing>;

const SEED: u64 = u64::from_le_bytes(*b"archie25");
const LAST_KNOWN_ID: u64 = 725_000;
const GAMES_PER_SET: usize = 2;

#[derive(Deserialize, Debug)]
struct Config {
    players: Vec<String>,
}

fn main() -> Result<()> {
    let mode = "query";

    if mode == "pair" {
        let mut tournament = out::read_tournament_file("/home/justin/Downloads/7s_open/t.json")?;
        let pairings = optimize::optimize(&tournament)?;
        tournament.add_new_pairings(pairings);
        tournament.output()?;
    } else if mode == "query" {
        // TODO Should probably figure out how to set played on BYE games.
        let mut tournament = out::read_tournament_file("/home/justin/Downloads/7s_open/t.json")?;
        // UNDO THIS
        // tournament.set_games_incomplete();
        //
        let player_map = tournament.build_player_map();
        println!("Debug: Initial Count {}", tournament.unresolved().count());
        let games_remaining =
            playtak::query(LAST_KNOWN_ID, &player_map, GAMES_PER_SET, &mut tournament)?;
        println!("Games Remaining: {}", games_remaining);
        if games_remaining != 0 {
            for g in tournament.unresolved() {
                println!(
                    "{} vs. {}",
                    player_map.get(&g.p1()).unwrap().name,
                    player_map.get(&g.p2()).unwrap().name,
                )
            }
        }
        tournament.output()?;
        tournament.print_standings();
    } else if mode == "init" {
        todo!()
    } else {
        println!("Unknown mode: {}", mode);
        unimplemented!();
    }
    Ok(())
}
