pub struct Zobrist {
    pub table: Vec<[u64; 3]>, // [cell_index][player_id] (0=empty, 1=me, 2=opp)
}

impl Zobrist {
    pub fn new(size: usize) -> Self {
        let mut table = vec![[0; 3]; size * size];
        let mut rng = Xorshift64 { state: 0x123456789ABCDEF };

        for i in 0..(size * size) {
            for p in 0..3 {
                table[i][p] = rng.next();
            }
        }
        
        Zobrist { table }
    }
}

// Simple Pseudo-Random Number Generator (no external deps like 'rand')
struct Xorshift64 {
    state: u64,
}

impl Xorshift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}
