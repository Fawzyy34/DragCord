//! The buffers an encoded frame travels in, kept between frames so a stream
//! allocates nothing per frame.

use crate::voice_connection::lock;

use std::{
    ops::Deref,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

/// The buffers one encoder's frames are encoded into, reused as their frames
/// are sent. [`Pool::checkout`] hands one out and [`Encoded`]'s drop brings
/// it back; neither ever waits for one to come back.
/// The most idle buffers a pool keeps, enough for the frames normally in
/// flight. More can be checked out during a burst and are freed on return.
pub const BUFFERS: usize = 3;
/// Keep ordinary interframes in small buffers even after a large keyframe.
const MIN_BUFFER: usize = 64 * 1024;

pub struct Pool {
    /// The most a frame of the encoder's size can need.
    max: usize,
    idle: Mutex<Vec<Vec<u8>>>,
    created: AtomicUsize,
    /// The bytes the pool's buffers hold now, idle and out on loan, and the
    /// most they have held: a stream's report shows both, so a pool that grew
    /// for one large frame says what it kept rather than how many buffers it
    /// made.
    live: AtomicUsize,
    peak: AtomicUsize,
}

/// The encoded bytes of one frame, in a buffer from its encoder's [`Pool`].
pub struct Encoded {
    buffer: Vec<u8>,
    len: usize,
    pool: Option<Arc<Pool>>,
}

impl Pool {
    /// A pool of buffers for an encoder's frames, which never need more than
    /// `max` bytes: enough for a keyframe of noise.
    pub fn new(max: usize) -> Self {
        Self {
            max,
            idle: Mutex::new(Vec::new()),
            created: AtomicUsize::new(0),
            live: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
        }
    }

    /// Gives the access unit room without growing the other buffers.
    pub fn checkout(self: &Arc<Self>, size: usize) -> Option<Encoded> {
        if size > self.max {
            return None;
        }
        let capacity = size
            .max(MIN_BUFFER)
            .checked_next_power_of_two()
            .unwrap_or(self.max)
            .min(self.max);
        let idle = {
            let mut idle = lock(&self.idle);
            idle.iter()
                .rposition(|buffer| buffer.capacity() == capacity)
                .map(|index| idle.remove(index))
        };
        let buffer = idle.unwrap_or_else(|| {
            let buffer = vec![0; capacity];
            self.created.fetch_add(1, Ordering::Relaxed);
            self.hold(buffer.capacity());
            buffer
        });
        Some(Encoded {
            buffer,
            len: size,
            pool: Some(self.clone()),
        })
    }

    /// The bytes the pool's buffers hold now, idle and out on loan, and the most
    /// they have held: a stream's report shows both, so a pool that grew for one
    /// large frame says what it kept rather than how many buffers it made.
    pub fn bytes(&self) -> (usize, usize) {
        (
            self.live.load(Ordering::Relaxed),
            self.peak.load(Ordering::Relaxed),
        )
    }

    /// Gives back the idle buffers now, for a machine short of memory. What is
    /// out on loan stays valid and can return to the pool as usual.
    pub fn trim(&self) {
        let mut idle = lock(&self.idle);
        let bytes: usize = idle.iter().map(Vec::capacity).sum();
        idle.clear();
        drop(idle);
        self.release(bytes);
    }

    /// Counts a buffer the pool has just made, and the high-water mark with it.
    fn hold(&self, capacity: usize) {
        let live = self.live.fetch_add(capacity, Ordering::Relaxed) + capacity;
        self.peak.fetch_max(live, Ordering::Relaxed);
    }

    /// Counts a buffer the pool has let go of.
    fn release(&self, capacity: usize) {
        self.live.fetch_sub(capacity, Ordering::Relaxed);
    }

    /// How many buffers the pool has allocated so far, for tests and logs: a
    /// pool that keeps allocating is one the stream is outrunning.
    pub fn created(&self) -> usize {
        self.created.load(Ordering::Relaxed)
    }
}

impl Encoded {
    /// The whole buffer, for an encoder to write a frame into: [`Self::finish`]
    /// says how much of it the frame is.
    pub fn spare(&mut self) -> &mut [u8] {
        &mut self.buffer
    }

    /// The number of bytes of [`Self::spare`] the encoder wrote.
    pub fn finish(&mut self, len: usize) {
        debug_assert!(len <= self.buffer.len());
        self.len = len;
    }
}

impl Deref for Encoded {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.buffer[..self.len]
    }
}

impl From<Vec<u8>> for Encoded {
    fn from(buffer: Vec<u8>) -> Self {
        let len = buffer.len();
        Self {
            buffer,
            len,
            pool: None,
        }
    }
}

impl Drop for Encoded {
    fn drop(&mut self) {
        let Some(pool) = self.pool.take() else {
            return;
        };
        let buffer = std::mem::take(&mut self.buffer);
        let mut idle = lock(&pool.idle);
        if idle.len() == BUFFERS {
            pool.release(idle.remove(0).capacity());
        }
        idle.push(buffer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_keyframes_do_not_grow_interframe_buffers() {
        let pool = Arc::new(Pool::new(4 * 1024 * 1024));
        for _ in 0..2 {
            let large = pool.checkout(700 * 1024).unwrap();
            let small = pool.checkout(20 * 1024).unwrap();
            assert_eq!(small.buffer.len(), MIN_BUFFER);
            assert_eq!(large.buffer.len(), 1024 * 1024);
        }
        assert_eq!(pool.created(), 2);
        assert_eq!(
            pool.bytes(),
            (1024 * 1024 + MIN_BUFFER, 1024 * 1024 + MIN_BUFFER)
        );
        assert!(pool.checkout(4 * 1024 * 1024 + 1).is_none());
        for buffer in (0..5)
            .map(|_| pool.checkout(100).unwrap())
            .collect::<Vec<_>>()
        {
            drop(buffer);
        }
        assert_eq!(pool.bytes().0, BUFFERS * MIN_BUFFER);
    }
}
