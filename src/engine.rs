use crate::board::Board;
use crate::search::Search;
use crate::tt::TranspositionTable;

pub struct Engine {
    pub board: Board,
    pub time_limit_ms: u128,
    pub tt: TranspositionTable,
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            board: Board::new(20),
            time_limit_ms: 4700,
            tt: TranspositionTable::new(50),
        }
    }

    pub fn start(&mut self, size: usize) {
        self.board = Board::new(size);
        self.tt = TranspositionTable::new(50);
    }

    pub fn turn(&mut self, x: usize, y: usize) -> (usize, usize) {
        self.board.set(x, y, 2);
        let (my_x, my_y) = self.get_best_move();
        self.board.set(my_x, my_y, 1);
        (my_x, my_y)
    }

    pub fn begin(&mut self) -> (usize, usize) {
        let center = self.board.size / 2;
        self.board.set(center, center, 1);
        (center, center)
    }

    pub fn board_loaded(&mut self) -> (usize, usize) {
        let (x, y) = self.get_best_move();
        self.board.set(x, y, 1);
        (x, y)
    }

    fn get_best_move(&mut self) -> (usize, usize) {
        if self.board.cells.iter().all(|&c| c == 0) {
            return (self.board.size/2, self.board.size/2);
        }
        
        let mut searcher = Search::new(self.time_limit_ms, &mut self.tt);
        searcher.search(&mut self.board)
    }
}
