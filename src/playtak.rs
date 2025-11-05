use super::Player;

const SIZE: usize = 6;
const LIMIT: usize = 25;

pub fn query(players: &[Player], games_per_set: usize) {
    todo!()
}

#[derive(Debug, Clone, Copy)]
pub enum GameResult {
    WhiteWin,
    BlackWin,
    Draw,
    Unresolved,
}

impl GameResult {
    pub fn white_score(&self) -> i64 {
        match self {
            GameResult::WhiteWin => 2,
            GameResult::BlackWin => 0,
            GameResult::Draw => 1,
            GameResult::Unresolved => unimplemented!(),
        }
    }
}

fn get_api_url(page: usize) -> String {
    format!(
        "https://api.playtak.com/v1/games-history?limit={LIMIT}&page={page}&size={SIZE}&type=tournament"
    )
}
