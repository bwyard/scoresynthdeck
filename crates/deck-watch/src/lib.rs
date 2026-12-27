//! Counts how often a thread asks for memory or gives it back. The sound thread must never do either,
//! because then it can wait for the rest of the computer. Only tests use this.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

/// How often a thread asked, since the last time somebody looked.
#[derive(Debug, Default)]
pub struct Tally(AtomicUsize);

impl Tally {
    #[must_use]
    pub const fn new() -> Self {
        Self(AtomicUsize::new(0))
    }

    /// Begins again at nothing.
    pub fn take(&self) -> usize {
        self.0.swap(0, Ordering::SeqCst)
    }
}

thread_local! {
    static WATCHED_BY: Cell<Option<&'static Tally>> = const { Cell::new(None) };
}

/// Counts everything that this thread asks from now on, or nothing any more.
pub fn watch(tally: Option<&'static Tally>) {
    WATCHED_BY.set(tally);
}

fn count() {
    // A thread that is ending is not watched any more.
    let tally = WATCHED_BY.try_with(Cell::get).ok().flatten();
    if let Some(Tally(asked)) = tally {
        asked.fetch_add(1, Ordering::SeqCst);
    }
}

/// The memory of the computer, with a look at who asks. Make it the `#[global_allocator]` of a test.
#[derive(Clone, Copy, Debug)]
pub struct Watched;

// SAFETY: every call goes to `System` as it came, so its promises hold here too. Counting asks for no memory:
// the thread local has a constant beginning and nothing to clean up.
unsafe impl GlobalAlloc for Watched {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: the caller promises what `System` needs.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: the caller promises what `System` needs.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, old: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count();
        // SAFETY: `old` came from `System`, with this layout.
        unsafe { System.realloc(old, layout, size) }
    }

    unsafe fn dealloc(&self, old: *mut u8, layout: Layout) {
        count();
        // SAFETY: `old` came from `System`, with this layout.
        unsafe { System.dealloc(old, layout) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hint::black_box;

    #[global_allocator]
    static MEMORY: Watched = Watched;

    #[test]
    fn it_counts_asking_growing_and_giving_back_of_a_watched_thread_only() {
        static HERE: Tally = Tally::new();
        drop(black_box(vec![1_u8; 100]));
        assert_eq!(HERE.take(), 0);
        watch(Some(&HERE));
        let mut kept = black_box(Vec::<u8>::with_capacity(8));
        assert_eq!(HERE.take(), 1);
        kept.reserve_exact(100);
        assert_eq!(HERE.take(), 1);
        let empty = black_box(vec![0_u8; 100]);
        assert_eq!(HERE.take(), 1);
        drop((kept, empty));
        assert_eq!(HERE.take(), 2);
        watch(None);
        drop(black_box(vec![1_u8; 100]));
        assert_eq!(HERE.take(), 0);
    }
}
