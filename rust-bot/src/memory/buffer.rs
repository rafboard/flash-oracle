use crate::core::Stimulus;
use dashmap::DashMap;
use std::time::{Duration, Instant};
use strsim::jaro_winkler;
use uuid::Uuid;

struct Cluster {
    representative_text: String,
    count: usize,
    #[allow(dead_code)] // Keep for future logic or debugging
    first_seen: Instant,
    #[allow(dead_code)] // Keep for future logic or debugging
    last_seen: Instant,
}

pub struct HotBuffer {
    /// Maps Cluster ID (UUID) -> Cluster Data
    clusters: DashMap<Uuid, Cluster>,
    similarity_threshold: f64, // e.g. 0.9
    ttl: Duration,
}

impl HotBuffer {
    pub fn new(ttl_seconds: u64) -> Self {
        Self {
            clusters: DashMap::new(),
            similarity_threshold: 0.9,
            ttl: Duration::from_secs(ttl_seconds),
        }
    }

    /// Checks if a stimulus is novel or spam.
    /// Returns true if it should be processed (i.e. it is NOVEL).
    /// Returns false if it is similar to an existing cluster (i.e. DUPLICATE/VIRAL).
    pub async fn check_virality(&self, stimulus: &Stimulus) -> bool {
        let text = &stimulus.content_text;

        let now = Instant::now();

        // 1. Cleanup expired clusters (lazy check or periodic?)
        // Implementing a simple lazy cleanup is tricky with iter_mut without locking whole map or careful logic.
        // For now, we accept minimal memory growth leak for the session duration or rely only on match logic.
        // To strictly follow spec/doc simple logic:

        // 2. Fuzzy Search
        // DashMap iter_mut allows concurrent access to shards.
        for mut entry in self.clusters.iter_mut() {
            let cluster = entry.value_mut();

            // Check expiry on read?
            if now.duration_since(cluster.last_seen) > self.ttl {
                // Technically we should remove it, but removing while iterating is hard in some maps.
                // We just ignore it or treat it as overwriteable?
                // For this task, let's just ignore expired clusters for matching purposes
                // effectively treating them as non-existent, and maybe we can't delete easily here.
                // Actually, if we match an expired cluster, we should probably "revive" it or treat as new?
                // Let's stick to the doc: "Iterate active clusters".
                continue;
            }

            let score = jaro_winkler(&cluster.representative_text, text);

            if score > self.similarity_threshold {
                cluster.count += 1;
                cluster.last_seen = now;
                return false; // It's a duplicate/viral variation
            }
        }

        // 3. New Cluster
        self.clusters.insert(
            Uuid::new_v4(),
            Cluster {
                representative_text: text.clone(),
                count: 1,
                first_seen: now,
                last_seen: now,
            },
        );

        true
    }
}
