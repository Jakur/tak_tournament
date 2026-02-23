use anyhow::{Result, anyhow};
use once_cell::sync::OnceCell;
pub use optimize::{BYE_ID, Pairing};
pub use out::{Game, Player, Tournament};
use serde::Deserialize;
use std::{collections::HashMap, fs::read_to_string};

use crate::{bracket_render::render_bracket, out::TournamentMeta};

mod bracket_render;
mod optimize;
mod out;
mod playtak;
mod rank;

pub type Series = Vec<Pairing>;

const SEED: u64 = u64::from_le_bytes(*b"nok2026B");
const LAST_KNOWN_ID: u64 = 820_000;
const GAMES_PER_SET: usize = 2;
const RATING_LIST: &'static str = "ratings.json";

static PLAYERS: OnceCell<Vec<String>> = OnceCell::new();

#[derive(Deserialize, Debug)]
struct Config {
    init: Initial,
    manual: Manual,
}

#[derive(Deserialize, Debug)]
struct Outcome {
    p1: String,
    p2: String,
    s1: i32,
    s2: i32,
}

#[derive(Deserialize, Debug)]
struct Manual {
    results: Vec<Outcome>,
}

#[derive(Deserialize, Debug)]
struct Initial {
    id: i32,
    name: String,
    players: Vec<String>,
    rounds: Vec<usize>,
}

fn main() -> Result<()> {
    render_bracket().unwrap();
    assert!(false);
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).ok_or_else(|| anyhow!("No argument input!"))?;
    let input_name = args.get(2).map_or("t.json", |v| v);

    let config_str = read_to_string("tournament.toml")?;
    let config: Config = toml::from_str(&config_str)?;
    let Config { init, manual } = config;

    PLAYERS.set(init.players.clone()).unwrap();

    if mode == "pair" {
        let mut tournament = out::read_tournament_file(input_name)?;
        let pairings = optimize::optimize(&tournament)?;
        tournament.add_new_pairings(pairings);
        tournament.output()?;
    } else if mode == "query" {
        // TODO Should probably figure out how to set played on BYE games.
        let mut tournament = out::read_tournament_file(input_name)?;
        // UNDO THIS
        // tournament.set_games_incomplete();
        //
        let player_map = tournament.build_player_map();
        let name_to_id: HashMap<_, _> = player_map
            .iter()
            .map(|(a, b)| (b.name.clone(), *a))
            .collect();
        println!("Debug: Initial Count {}", tournament.unresolved().count());
        let games_remaining =
            playtak::query(LAST_KNOWN_ID, &player_map, GAMES_PER_SET, &mut tournament)?;
        println!("Games Remaining: {}", games_remaining);
        let required_games_per_set = tournament.next_pairing_kind().games();
        if games_remaining != 0 {
            for g in tournament.unresolved() {
                println!(
                    "{} vs. {} ({})",
                    player_map.get(&g.p1()).unwrap().name,
                    player_map.get(&g.p2()).unwrap().name,
                    g.get_id()
                );
                for res in manual.results.iter() {
                    let p1 = name_to_id.get(&res.p1).copied().unwrap_or(-1);
                    let p2 = name_to_id.get(&res.p2).copied().unwrap_or(-1);
                    if (p1 == g.p1() || p1 == g.p2()) && (p2 == g.p2() || p2 == g.p1()) {
                        println!("Manually updating the above game...");
                        if p1 == g.p1() {
                            // No swap
                            g.add_game(0, res.s1, res.s2);
                        } else {
                            // Swap
                            g.add_game(0, res.s2, res.s1);
                        }
                        if g.num_games() == required_games_per_set {
                            g.set_played();
                        }
                    }
                }
            }
        }
        println!(
            "Games Remaining after manual overrides: {}",
            tournament.unresolved().count()
        );
        tournament.output()?;
        tournament.print_standings();
    } else if mode == "init" {
        let players = init
            .players
            .iter()
            .enumerate()
            .map(|(i, name)| Player::new(i as i32 + 1, name.clone(), 0)) // Leave 0 for BYE
            .collect();
        let meta = TournamentMeta::new(init.id, init.name, init.rounds, 0);
        let tournament = Tournament::new(meta, players, Vec::new());
        tournament.output()?;
    } else {
        println!("Unknown mode: {}", mode);
        unimplemented!();
    }
    Ok(())
}
