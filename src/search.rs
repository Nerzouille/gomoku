use crate::board::Board;
use crate::eval::Eval;
use crate::tt::{TranspositionTable, Flag};
use std::time::Instant;

pub struct Search<'a> {
    start_time: Instant,
    time_limit_ms: u128,
    tt: &'a mut TranspositionTable,
}

impl<'a> Search<'a> {
    pub fn new(time_limit_ms: u128, tt: &'a mut TranspositionTable) -> Self {
        Search {
            start_time: Instant::now(),
            time_limit_ms,
            tt,
        }
    }

    pub fn search(&mut self, board: &mut Board) -> (usize, usize) {
        self.start_time = Instant::now();
        let mut best_move = (board.size/2, board.size/2);
        
        let valid_moves = board.get_valid_moves();
        if valid_moves.is_empty() { return (0,0); }
        
        // Move Ordering
        let mut scored_moves: Vec<((usize, usize), i32)> = valid_moves.into_iter().map(|(x, y)| {
            board.set(x, y, 1);
            let score = Eval::evaluate(board, 1);
            board.set(x, y, 0);
            ((x, y), score)
        }).collect();
        
        scored_moves.sort_by(|a, b| b.1.cmp(&a.1));
        let ordered_moves: Vec<(usize, usize)> = scored_candidates_limited(&scored_moves, 15);

        for depth in 1..=12 {
            let mut alpha = -i32::MAX;
            let beta = i32::MAX;
            let mut current_best = None;

            for &(x, y) in &ordered_moves {
                if self.is_timeout() { break; }

                board.set(x, y, 1);
                let score = -self.negamax(board, depth - 1, -beta, -alpha, 2);
                board.set(x, y, 0);

                if score > alpha {
                    alpha = score;
                    current_best = Some((x, y));
                }
            }

            if self.is_timeout() { break; }
            if let Some(mv) = current_best {
                best_move = mv;
            }
            if alpha >= 500_000 { break; }
        }
        
        best_move
    }

    fn is_timeout(&self) -> bool {
        self.start_time.elapsed().as_millis() > (self.time_limit_ms - 150)
    }

    fn negamax(&mut self, board: &mut Board, depth: u8, mut alpha: i32, mut beta: i32, player: u8) -> i32 {
        let alpha_orig = alpha;

        if let Some(entry) = self.tt.get(board.hash) {
            if entry.depth >= depth {
                match entry.flag {
                    Flag::Exact => return entry.score,
                    Flag::LowerBound => alpha = alpha.max(entry.score),
                    Flag::UpperBound => beta = beta.min(entry.score),
                }
                if alpha >= beta {
                    return entry.score;
                }
            }
        }

        if self.is_timeout() { return 0; }
        
        if depth == 0 {
            let score = Eval::evaluate(board, 1); 
            return if player == 1 { score } else { -score };
        }

        let mut moves = board.get_valid_moves();
        if moves.is_empty() { return 0; }
        
        let center = board.size as i32 / 2;
        moves.sort_by_key(|&(x, y)| {
            let dx = x as i32 - center;
            let dy = y as i32 - center;
            dx*dx + dy*dy
        });
        
        let mut value = -i32::MAX;
        
        for (x, y) in moves {
             board.set(x, y, player);
             let score = -self.negamax(board, depth - 1, -beta, -alpha, 3 - player);
             board.set(x, y, 0);

             value = value.max(score);
             alpha = alpha.max(value);
             if alpha >= beta {
                 break;
             }
             if self.is_timeout() { break; }
        }
        
        let flag = if value <= alpha_orig {
            Flag::UpperBound
        } else if value >= beta {
            Flag::LowerBound
        } else {
            Flag::Exact
        };
        
        self.tt.store(board.hash, depth, value, flag);
        
        value
    }
}

fn scored_candidates_limited(scored: &[((usize, usize), i32)], limit: usize) -> Vec<(usize, usize)> {
    scored.iter().take(limit).map(|&(mv, _)| mv).collect()
}