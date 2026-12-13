//! Summary line that expands into the steps an agent took.

mod chain_of_thought;

pub use chain_of_thought::{
    ChainOfThought, ChainOfThoughtStyle, ChainStep, ChainStepStatus, ResolvedChainOfThoughtStyle,
    resolve_chain_of_thought_style,
};
