use crate::board::Board;

pub struct Eval;

const WIN: i32 = 1_000_000;
const OPEN_FOUR: i32 = 100_000;
const OPEN_THREE: i32 = 10_000;

impl Eval {
    pub fn evaluate(board: &Board, player: u8) -> i32 {
        let mut score = 0;
        let opponent = 3 - player;
        let size = board.size;
        let cells = &board.cells;

        fn evaluate_line<I>(indices: I, cells: &[u8], player: u8, opponent: u8) -> i32 
        where I: Iterator<Item = usize> {
            let line: Vec<u8> = indices.map(|i| cells[i]).collect();
            if line.len() < 5 { return 0; }
            
            let mut line_score = 0;
            for i in 0..=(line.len() - 5) {
                let w = &line[i..i+5];
                let mut p_cnt = 0;
                let mut o_cnt = 0;
                for &c in w {
                    if c == player { p_cnt += 1; }
                    else if c == opponent { o_cnt += 1; }
                }

                if p_cnt > 0 && o_cnt == 0 {
                    line_score += match p_cnt {
                        5 => WIN,
                        4 => OPEN_FOUR,
                        3 => OPEN_THREE,
                        2 => 100,
                        _ => 10
                    };
                } else if o_cnt > 0 && p_cnt == 0 {
                    // Defensive heuristic
                    line_score -= match o_cnt {
                        5 => WIN * 3,
                        4 => OPEN_FOUR * 3,
                        3 => OPEN_THREE * 3,
                        2 => 200,
                        _ => 20
                    };
                }
            }
            line_score
        }

        // Horizontal
        for y in 0..size {
            score += evaluate_line((y*size)..(y*size+size), cells, player, opponent);
        }
        // Vertical
        for x in 0..size {
            score += evaluate_line((0..size).map(|y| y * size + x), cells, player, opponent);
        }
        // Diagonals
        for k in 0..(size - 4) {
            score += evaluate_line((0..size-k).map(|i| (i)*size + (k+i)), cells, player, opponent);
            if k > 0 {
                score += evaluate_line((0..size-k).map(|i| (k+i)*size + i), cells, player, opponent);
            }
        }
        for k in 4..size {
             score += evaluate_line((0..=k).map(|i| i*size + (k-i)), cells, player, opponent);
        }
        for k in 1..(size-4) {
            score += evaluate_line((0..(size-k)).map(|i| (k+i)*size + (size - 1 - i)), cells, player, opponent);
        }

        score
    }
}
