//! Room in one shared buffer, handed out in runs and taken back: first fit,
//! neighbours joined on the way back. Units are whatever the caller counts
//! (vertices, indices).

/// Free runs of a buffer of [`Pool::size`] units.
#[derive(Debug, Clone, Default)]
pub struct Pool {
    size: u32,
    /// `(first, count)`, in order, never touching.
    free: Vec<(u32, u32)>,
}

impl Pool {
    pub fn new(size: u32) -> Self {
        Self { size, free: if size > 0 { vec![(0, size)] } else { Vec::new() } }
    }

    /// Units the buffer must hold.
    pub fn size(&self) -> u32 {
        self.size
    }

    /// Units nobody has.
    pub fn room(&self) -> u32 {
        self.free.iter().map(|f| f.1).sum()
    }

    /// A run of `n` units: the first that fits. When none does the buffer
    /// doubles until one would, up to `max` units; `None`: not even then.
    pub fn take(&mut self, n: u32, max: u32) -> Option<u32> {
        if n == 0 {
            return Some(0);
        }
        if let Some(k) = self.free.iter().position(|f| f.1 >= n) {
            let (at, have) = self.free[k];
            if have == n {
                self.free.remove(k);
            } else {
                self.free[k] = (at + n, have - n);
            }
            return Some(at);
        }
        // What is free at the very end counts towards the run.
        let tail = self.free.last().filter(|f| f.0 + f.1 == self.size).map_or(0, |f| f.1);
        let need = u64::from(self.size) + u64::from(n - tail);
        if need > u64::from(max) {
            return None;
        }
        let mut size = u64::from(self.size.max(1));
        while size < need {
            size *= 2;
        }
        let was = self.size;
        self.size = size.min(u64::from(max)) as u32;
        self.give(was, self.size - was);
        self.take(n, max)
    }

    /// Take a run back.
    pub fn give(&mut self, at: u32, n: u32) {
        if n == 0 {
            return;
        }
        let k = self.free.partition_point(|f| f.0 < at);
        self.free.insert(k, (at, n));
        if k + 1 < self.free.len() && at + n == self.free[k + 1].0 {
            self.free[k].1 += self.free[k + 1].1;
            self.free.remove(k + 1);
        }
        if k > 0 && self.free[k - 1].0 + self.free[k - 1].1 == at {
            self.free[k - 1].1 += self.free[k].1;
            self.free.remove(k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Guard: runs never overlap, whatever comes and goes, and all of the room
    /// is one piece again once everything is back.
    #[test]
    fn runs_never_overlap_and_come_back_whole() {
        let mut p = Pool::new(1000);
        let mut held: Vec<(u32, u32)> = Vec::new();
        let mut x = 12_345u32;
        for step in 0..4000 {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            if step % 3 != 2 || held.is_empty() {
                let n = 1 + (x >> 20) % 300;
                if let Some(at) = p.take(n, 20_000) {
                    assert!(at + n <= p.size());
                    assert!(held.iter().all(|h| at + n <= h.0 || h.0 + h.1 <= at), "{at}+{n} overlaps");
                    held.push((at, n));
                }
            } else {
                let (at, n) = held.swap_remove((x >> 8) as usize % held.len());
                p.give(at, n);
            }
            assert_eq!(p.room() + held.iter().map(|h| h.1).sum::<u32>(), p.size());
        }
        assert!(p.size() <= 20_000);
        for (at, n) in held {
            p.give(at, n);
        }
        assert_eq!(p.free, [(0, p.size())]);
    }

    #[test]
    fn a_full_pool_grows_to_its_limit_and_no_further() {
        let mut p = Pool::new(10);
        assert_eq!(p.take(8, 40), Some(0));
        assert_eq!((p.take(12, 40), p.size()), (Some(8), 20), "the two units at the end count");
        assert_eq!((p.take(20, 40), p.size()), (Some(20), 40));
        assert_eq!((p.take(1, 40), p.size()), (None, 40));
        p.give(8, 12);
        assert_eq!(p.take(0, 40), Some(0));
        assert_eq!(p.take(12, 40), Some(8));
    }
}
