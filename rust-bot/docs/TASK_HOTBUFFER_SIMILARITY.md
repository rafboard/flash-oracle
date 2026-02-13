# Technical Task: HotBuffer Similarity Logic

**Status:** Pending Implementation
**Target Module:** `src/memory/buffer.rs`
**Reference:** BRAIN_TECHNICAL_SPEC_v3.md (Section 2.1)

## 1. The Problem
Current implementation in `HotBuffer` performs **Exact String Matching** deduplication:
```rust
// Current Logic
let key = &stimulus.content_text;
if self.cache.contains(key) { ... }
```
**Deficiency:** This fails to detect slightly modified spam or viral variations (e.g., "Buy $ETH now!" vs "Buy $ETH now!!!"). The specification requires a **>0.9 similarity check** to collapse viral events.

## 2. Objective
Upgrade `HotBuffer::check_virality` to detect and group semantically similar messages within the time window (`ttl`).

## 3. Implementation Strategy

### 3.1 Dependencies
Add a string similarity crate to `Cargo.toml`.
*   **Recommended:** `strsim` (lightweight) or `sorensen` (Dice coefficient).
*   **Metric:** Normalized Levenshtein or Jaro-Winkler (0.0 to 1.0).

### 3.2 Logic Change
Instead of a simple Key-Value lookup, we need to iterate through active "Cluster Keys" in the buffer to find a match.

**Proposed Algorithm:**
1.  **Store Clusters:** The cache should map `ClusterID -> (RepresentativeText, Count, Timestamp)`.
2.  **Check Process:**
    *   On new message `M`:
    *   Iterate over active clusters.
    *   Calculate similarity `S` between `M` and `Cluster.RepresentativeText`.
    *   If `S > 0.9`:
        *   Hit! Increment cluster count.
        *   Return `false` (Duplicate/Viral).
    *   If no match found:
        *   Create new Cluster with `M` as representative.
        *   Return `true` (Novel).

### 3.3 Performance Consideration
To avoid O(N) comparisons on high load:
*   **Optimization:** Use **SimHash** or **MinHash** (Locality Sensitive Hashing) if throughput exceeds >100 msgs/sec.


## 4. Required Code Changes

### `Cargo.toml`
```toml
[dependencies]
strsim = "0.10"
```

### `src/memory/buffer.rs`
Refactor the struct to hold clusters instead of raw strings.

```rust
use strsim::jaro_winkler;

struct Cluster {
    representative_text: String,
    count: usize,
    first_seen: Instant,
    last_seen: Instant,
}

pub struct HotBuffer {
    clusters: DashMap<Uuid, Cluster>, // Use UUID as cluster ID
    similarity_threshold: f64,        // 0.9
    ttl: Duration,
}

impl HotBuffer {
    pub async fn check_virality(&self, stimulus: &Stimulus) -> bool {
        let text = &stimulus.content_text;
        
        // 1. cleanup expired (optional, or do it periodically)
        
        // 2. Fuzzy Search
        for mut cluster in self.clusters.iter_mut() {
            let score = jaro_winkler(&cluster.representative_text, text);
            
            if score > self.similarity_threshold {
                cluster.count += 1;
                cluster.last_seen = Instant::now();
                return false; // It's a duplicate/viral variation
            }
        }
        
        // 3. New Cluster
        self.clusters.insert(Uuid::new_v4(), Cluster {
            representative_text: text.clone(),
            count: 1,
            first_seen: Instant::now(),
            last_seen: Instant::now(),
        });
        
        true
    }
}
```
