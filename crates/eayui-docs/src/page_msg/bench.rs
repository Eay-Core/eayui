//! Typed messages for the `bench` docs page.

/// Typed messages for this docs page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum BenchPageMsg {
    BenchContinuous,
    BenchJumpBase(usize),
    BenchModeBase(usize),
    BenchPulse,
    BenchTierBase(usize),
}

impl BenchPageMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::BenchContinuous => crate::benchmarks::ACT_BENCH_CONTINUOUS,
            Self::BenchJumpBase(i) => crate::benchmarks::ACT_BENCH_JUMP_BASE + i as u64,
            Self::BenchModeBase(i) => crate::benchmarks::ACT_BENCH_MODE_BASE + i as u64,
            Self::BenchPulse => crate::benchmarks::ACT_BENCH_PULSE,
            Self::BenchTierBase(i) => crate::benchmarks::ACT_BENCH_TIER_BASE + i as u64,
        }
    }
}
