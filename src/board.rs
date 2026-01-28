use crate::zobrist::Zobrist;

#[derive(Clone)]
pub struct Board {
    pub size: usize,
    pub cells: Vec<u8>,
    pub hash: u64,
    zobrist: std::rc::Rc<Zobrist>,
}

impl Board {
    pub fn new(size: usize) -> Self {
        let zobrist = std::rc::Rc::new(Zobrist::new(size));
        Board {
            size,
            cells: vec![0; size * size],
            hash: 0,
            zobrist,
        }
    }

    #[inline(always)]
    pub fn index(&self, x: usize, y: usize) -> usize {
        y * self.size + x
    }

    pub fn set(&mut self, x: usize, y: usize, player: u8) {
        if x < self.size && y < self.size {
            let idx = self.index(x, y);
            let old_player = self.cells[idx];
            
            if old_player != 0 {
                self.hash ^= self.zobrist.table[idx][old_player as usize];
            }
            
            self.cells[idx] = player;
            
            if player != 0 {
                self.hash ^= self.zobrist.table[idx][player as usize];
            }
        }
    }

    pub fn get_valid_moves(&self) -> Vec<(usize, usize)> {
        let mut moves = Vec::new();
        let s = self.size as i32;
        
        if self.hash == 0 && self.cells.iter().all(|&c| c == 0) {
             return vec![(self.size/2, self.size/2)];
        }

        let mut near = vec![false; self.cells.len()];
        let mut has_stones = false;
        
        for y in 0..self.size {
            for x in 0..self.size {
                if self.cells[y * self.size + x] != 0 {
                    has_stones = true;
                    for dy in -2..=2 {
                        for dx in -2..=2 {
                            let nx = x as i32 + dx;
                            let ny = y as i32 + dy;
                            if nx >= 0 && nx < s && ny >= 0 && ny < s {
                                let idx = (ny * s + nx) as usize;
                                if self.cells[idx] == 0 {
                                    near[idx] = true;
                                }
                            }
                        }
                    }
                }
            }
        }
        
        if !has_stones {
             return vec![(self.size/2, self.size/2)];
        }

        for i in 0..near.len() {
            if near[i] {
                moves.push((i % self.size, i / self.size));
            }
        }
        moves
    }
}