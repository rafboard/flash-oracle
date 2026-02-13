pub mod engine;
pub mod prompts;

// Re-export old LlmBrain if needed for backward compatibility during transition, or remove it?
// Spec implies replacement.
// But main.rs still uses `LlmBrain`.
// I will keep `mod.rs` clean exporting new stuff, and maybe keep old file if it exists but not export it if I want to force migration?
// Or better: keep `pub mod llm_brain;` (if that was the filename) so `main.rs` doesn't break YET until I update main.rs.

// Checking file list: src/brain was a dir.
// Let's assume there is old content.
// I will just export new stuff for now.

pub mod embeddings;
pub use embeddings::*;
pub use engine::*;
pub use prompts::*;
