#[derive(Clone, Copy, PartialEq)]
pub enum Flag {
    Exact,
    LowerBound, // Alpha
    UpperBound, // Beta
}

#[derive(Clone, Copy)]
pub struct TTEntry {
    pub hash: u64,
    pub depth: u8,
    pub score: i32,
    pub flag: Flag,
}

pub struct TranspositionTable {
    entries: Vec<Option<TTEntry>>,
    size: usize,
}

impl TranspositionTable {
    pub fn new(size_mb: usize) -> Self {
        // Size of TTEntry is 8+1+4+1 (padding) ~= 16 bytes
        // 70MB max allowed. Let's use 64MB safely.
        // 64 * 1024 * 1024 / 16 = ~4 million entries.
        let num_entries = (size_mb * 1024 * 1024) / std::mem::size_of::<TTEntry>();
        
        TranspositionTable {
            entries: vec![None; num_entries],
            size: num_entries,
        }
    }

    pub fn get(&self, hash: u64) -> Option<TTEntry> {
        let idx = (hash as usize) % self.size;
        if let Some(entry) = self.entries[idx] {
            if entry.hash == hash {
                return Some(entry);
            }
        }
        None
    }

    pub fn store(&mut self, hash: u64, depth: u8, score: i32, flag: Flag) {
        let idx = (hash as usize) % self.size;
        
        // Simple replacement strategy: Always replace
        // Better: Replace if new depth >= old depth
        if let Some(old) = self.entries[idx] {
            if old.depth > depth {
                return; // Keep the deeper search
            }
        }

        self.entries[idx] = Some(TTEntry {
            hash,
            depth,
            score,
            flag,
        });
    }
}
