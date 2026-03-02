use crate::rank;

use super::{Game, Player};
use anyhow::Result;
use argmin::core::{CostFunction, Executor};
use argmin::solver::simulatedannealing::{Anneal, SimulatedAnnealing};
use rand::{Rng, RngCore};
use rand::{SeedableRng, seq::SliceRandom};
use rand_xoshiro::Xoshiro128PlusPlus as Xoshiro;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use super::{SEED, Series, Tournament};

const BAD: i64 = 1_000_000;
const RANK_PENALTY: i64 = 1;
const MULTIPLIER: i64 = 100;
pub const BYE_ID: i32 = 0; // Backwards compatibility 

pub fn optimize(tournament: &Tournament) -> Result<Series> {
    let rng = Xoshiro::seed_from_u64(SEED);
    let solver = SimulatedAnnealing::new_with_rng(100.0, rng)?;
    let pairing_style = tournament.next_pairing_kind();
    dbg!(&pairing_style);
    let pairings = Pairings::initialize(&tournament, pairing_style);
    dbg!(&pairings.history.get_score(&tournament.get_player(1)));
    let init_state = pairings.init_data.clone();
    let exec = Executor::new(pairings, solver)
        .timeout(std::time::Duration::from_secs(5))
        .configure(|e| e.param(init_state));
    let solution = exec.run()?;
    solution
        .state
        .best_param
        .ok_or_else(|| anyhow::anyhow!("Bad State"))
}

pub struct History<'a> {
    data: HashMap<Player, Vec<&'a Game>>,
}

impl<'a> History<'a> {
    pub fn new(data: HashMap<Player, Vec<&'a Game>>) -> Self {
        Self { data }
    }

    pub fn is_repeat(&self, game: &Pairing) -> bool {
        if let Some(list) = self.data.get(&game.white) {
            list.iter().any(|g| g.has_player(&game.black))
        } else {
            false
        }
    }
    pub fn has_bye(&self, player: &Player) -> bool {
        if let Some(list) = self.data.get(player) {
            list.iter().any(|g| g.is_bye())
        } else {
            false
        }
    }
    pub fn get_score(&self, player: &Player) -> i32 {
        if let Some(list) = self.data.get(player) {
            list.iter().fold(0, |acc, g| acc + g.score(player)) + player.bonus
        } else {
            player.bonus
        }
    }
    pub fn color_counts(&self) {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct Pairing {
    pub white: Player,
    pub black: Player,
}

impl Pairing {
    fn new(white: Player, black: Player) -> Self {
        Self { white, black }
    }

    fn is_bye(&self) -> bool {
        self.white.id == BYE_ID || self.black.id == BYE_ID
    }
    fn has_player(&self, player: &Player) -> bool {
        self.white == *player || self.black == *player
    }
    fn swap_colors(&mut self) {
        std::mem::swap(&mut self.white, &mut self.black);
    }
}

#[derive(Debug, Clone, Copy)]
pub enum RoundType {
    Single,
    Double,
}

impl RoundType {
    pub fn games(self) -> usize {
        match self {
            RoundType::Single => 1,
            RoundType::Double => 2,
        }
    }
}

struct Pairings<'a> {
    tournament: &'a Tournament,
    history: History<'a>,
    style: RoundType,
    init_data: Series,
    rng: Arc<Mutex<Xoshiro>>,
}

impl<'a> Pairings<'a> {
    fn initialize(tournament: &'a Tournament, style: RoundType) -> Self {
        let mut players = tournament.valid_players();
        let mut rng = Xoshiro::seed_from_u64(SEED);
        let init_data = match style {
            RoundType::Single => {
                if players.len() % 2 == 1 {
                    players.push(Player::bye());
                }
                players.shuffle(&mut rng);
                players
                    .chunks(2)
                    .map(|c| Pairing::new(c[0].clone(), c[1].clone()))
                    .collect()
            }
            RoundType::Double => {
                let mut doubled = players.clone();
                doubled.extend_from_slice(&players);
                doubled.shuffle(&mut rng);
                doubled
                    .chunks(2)
                    .map(|c| Pairing::new(c[0].clone(), c[1].clone()))
                    .collect()
            }
        };
        Self {
            tournament,
            history: tournament.construct_history(),
            style,
            init_data,
            rng: Arc::new(Mutex::new(rng)),
        }
    }
}

impl<'a> CostFunction for Pairings<'a> {
    type Param = Series;

    type Output = f64;

    fn cost(&self, param: &Self::Param) -> Result<Self::Output, argmin::core::Error> {
        let num_players = crate::PLAYERS.get().unwrap().len() as i32;
        let mut badness = 0;
        for pairing in param.iter() {
            // Todo do not give double byes
            // Players cannot play themselves!
            if pairing.white == pairing.black {
                badness += 100 * BAD;
            }
            // The match should not feature the same two players as a previous round
            if self.history.is_repeat(pairing) {
                badness += BAD;
            }
            if self.tournament.shares_team(&pairing.white, &pairing.black) {
                badness += BAD;
            }
            let white_score = self.history.get_score(&pairing.white);
            let black_score = self.history.get_score(&pairing.black);
            badness += MULTIPLIER * ((white_score - black_score).pow(2) as i64);

            // let rank_diff = rank::ranking_diff(&pairing.white.name, &pairing.black.name);
            // let ideal_rank_diff = num_players / 2; // Halfway
            // badness += RANK_PENALTY * (rank_diff - ideal_rank_diff).abs() as i64
        }
        // Check for double rounds including two of the same pairings
        if let RoundType::Double = self.style {
            for i in 0..param.len() {
                for j in i + 1..param.len() {
                    let pairing1 = &param[i];
                    let pairing2 = &param[j];
                    if pairing2.has_player(&pairing1.white) && pairing2.has_player(&pairing1.black)
                    {
                        badness += BAD; // Repeat
                        break;
                    }
                }
            }
        }
        Ok(badness as f64)
    }
}

impl<'a> Anneal for Pairings<'a> {
    type Param = Series;

    type Output = Series;

    type Float = f64;

    fn anneal(&self, param: &Self::Param, extent: Self::Float) -> Result<Self::Output> {
        // Use the "strength" of the annealing to determine an integer number of swaps
        let num_iters = (extent as usize).clamp(1, 100);
        let mut out = param.clone();
        for _ in 0..num_iters {
            // Either swap colors of a pairing, or swap players of separate pairings

            // This is not actually multi-threaded, so we can make a long critical section
            let mut rng = self.rng.lock().unwrap();
            if rng.random_bool(0.5) {
                // Color Swap
                let idx = rng.next_u32() as usize % out.len();
                out[idx].swap_colors();
            } else {
                // Pairing Swap
                let idx1 = rng.next_u32() as usize % out.len();
                let idx2 = rng.next_u32() as usize % out.len();
                // Just ignore the chance that the indices collide
                let is_white = rng.random_bool(0.5);
                if is_white {
                    let white1 = out[idx1].white.clone();
                    let white2 = out[idx2].white.clone();
                    out[idx1].white = white2;
                    out[idx2].white = white1;
                } else {
                    let black1 = out[idx1].black.clone();
                    let black2 = out[idx2].black.clone();
                    out[idx1].black = black2;
                    out[idx2].black = black1;
                }
            }
        }
        Ok(out)
    }
}
