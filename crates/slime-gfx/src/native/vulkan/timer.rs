//! Timing the passes, by the timestamps that the GPU writes.

use std::sync::Arc;
use std::time::Duration;

use ash::vk;

use super::adapter::Clock;
use super::device::Device;
use super::{Held, KEPT_BY_THE_DRIVER, Object};
use crate::native::Failure;

/// Room for timestamps, two for each pass timed.
#[derive(Debug)]
pub(crate) struct Queries {
    raw: vk::QueryPool,
    held: Held,
}

/// The two timestamps of a pass: the first, and the next one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pair {
    pool: vk::QueryPool,
    first: u32,
}

impl Queries {
    /// The two of the pass `index`.
    pub(crate) fn pair(&self, index: u32) -> Pair {
        Pair {
            pool: self.raw,
            first: 2 * index,
        }
    }

    /// How long each of the passes `first` to `first + count` took, in work that has ended. `None` if the
    /// driver does not say, for lack of memory for example, or as it loses the device.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(crate) fn read(&self, first: u32, count: u32) -> Option<Vec<Duration>> {
        let device = &self.held.device;
        let clock = device.clock?;
        let mut ticks = vec![[0_u64; 2]; count as usize];
        // SAFETY: the queries are within the pool, which lives; each pair of numbers has room for the two
        // timestamps of 64 bits asked.
        let read = unsafe {
            device.raw.get_query_pool_results(
                self.raw,
                2 * first,
                ticks.as_flattened_mut(),
                vk::QueryResultFlags::TYPE_64,
            )
        };
        match read {
            Ok(()) => {}
            // Not an error: times that the driver does not have cost nothing else.
            Err(vk::Result::NOT_READY) => return None,
            Err(error) => {
                // Nor does memory that lacks: the next ones come.
                let _ = device.refused("reading the time of a pass", error);
                return None;
            }
        }
        Some(
            ticks
                .into_iter()
                .map(|[start, end]| clock.between(start, end))
                .collect(),
        )
    }
}

impl Clock {
    /// The time from `start` to `end`, less than what the clock counts before it starts again from zero,
    /// about an hour for one of 36 bits, as Intel's.
    fn between(self, start: u64, end: u64) -> Duration {
        let counted = u64::MAX >> (64 - self.bits);
        let ticks = end.wrapping_sub(start) & counted;
        Duration::from_nanos((ticks as f64 * f64::from(self.period)) as u64)
    }
}

impl Device {
    /// Makes room for the timestamps of `passes` passes.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is made.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(crate) fn create_queries(
        self: &Arc<Self>,
        label: &str,
        passes: u32,
    ) -> Result<Queries, Failure> {
        let info = vk::QueryPoolCreateInfo::default()
            .query_type(vk::QueryType::TIMESTAMP)
            .query_count(2 * passes);
        // SAFETY: the device's queue writes timestamps, or the caller asks for none.
        let raw = unsafe { self.raw.create_query_pool(&info, None) }
            .map_err(|error| self.refused("creating a timer", error))?;
        self.name(raw, label);
        Ok(Queries {
            raw,
            held: Held::new(self, Object::Queries(raw), KEPT_BY_THE_DRIVER, None),
        })
    }

    /// Writes the first timestamp of `pair` in `into`, once the work before is done.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn start_time(&self, into: vk::CommandBuffer, pair: Pair) {
        // SAFETY: `into` is being recorded, outside of a pass; no work under way writes these queries, whose
        // times were read, and their pool lives until the submission ends.
        unsafe {
            self.raw
                .cmd_reset_query_pool(into, pair.pool, pair.first, 2);
            self.write_time(into, pair.pool, pair.first);
        }
    }

    /// Writes the second, once the pass is done.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn end_time(&self, into: vk::CommandBuffer, pair: Pair) {
        // SAFETY: as above, and `start_time` reset it.
        unsafe { self.write_time(into, pair.pool, pair.first + 1) };
    }

    /// # Safety
    ///
    /// As [`vkCmdWriteTimestamp2`](https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdWriteTimestamp2.html).
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    unsafe fn write_time(&self, into: vk::CommandBuffer, pool: vk::QueryPool, query: u32) {
        // At the end of all the work before, as wgpu does: a pass's time holds nothing of the last one's.
        // SAFETY: as the caller promises.
        unsafe {
            self.raw
                .cmd_write_timestamp2(into, vk::PipelineStageFlags2::ALL_COMMANDS, pool, query);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pass_during_which_the_clock_starts_again_keeps_its_time() {
        let clock = Clock {
            period: 10.0,
            bits: 36,
        };
        let last = (1 << 36) - 1;
        assert_eq!(clock.between(5, 9), Duration::from_nanos(40));
        assert_eq!(clock.between(last, 2), Duration::from_nanos(30));
        // The bits that do not count may hold anything.
        assert_eq!(clock.between(5, 9 | 1 << 40), Duration::from_nanos(40));
        let whole = Clock { bits: 64, ..clock };
        assert_eq!(whole.between(u64::MAX, 0), Duration::from_nanos(10));
    }
}
