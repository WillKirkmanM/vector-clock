use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::Hash;

/// A Vector Clock implementation.
/// `T` represents the type of the Actor ID (e.g., String, u32).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorClock<T>
where
    T: Hash + Eq + Clone,
{
    /// The ID of the local actor owning this clock.
    id: T,
    /// The map of Actor IDs to their counter values.
    versions: HashMap<T, u64>,
}

impl<T> VectorClock<T>
where
    T: Hash + Eq + Clone,
{
    /// Creates a new Vector Clock for a specific actor.
    pub fn new(id: T) -> Self {
        let mut versions = HashMap::new();
        versions.insert(id.clone(), 0);
        Self { id, versions }
    }

    /// Increments the local actor's logical clock.
    /// This should be called before sending a message or recording an internal event.
    pub fn inc(&mut self) {
        self.versions
            .entry(self.id.clone())
            .and_modify(|c| *c += 1)
            .or_insert(1);
    }

    /// Merges an incoming vector clock into the current one.
    /// This takes the maximum value for every entry.
    /// This should be called upon receiving a message.
    pub fn merge(&mut self, other: &VectorClock<T>) {
        for (actor, &counter) in &other.versions {
            let entry = self.versions.entry(actor.clone()).or_insert(0);
            *entry = (*entry).max(counter);
        }
    }

    /// Returns the current counter for a specific actor.
    pub fn get(&self, actor_id: &T) -> u64 {
        *self.versions.get(actor_id).unwrap_or(&0)
    }
}

/// Implementing PartialOrd allows us to use comparison operators (<, >, <=, >=).
/// It returns:
/// - Some(Ordering::Equal) if clocks are identical.
/// - Some(Ordering::Less) if self causally precedes other.
/// - Some(Ordering::Greater) if self causally follows other.
/// - None if the clocks are concurrent (no causal relationship).
impl<T> PartialOrd for VectorClock<T>
where
    T: Hash + Eq + Clone,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let mut self_has_greater = false;
        let mut other_has_greater = false;

        // Collect all unique actors from both clocks
        // Note: In a real system, you might iterate just one map and check lookup on the other,
        // but unioning keys covers edge cases where one clock is missing an actor entirely.
        let all_actors: Vec<&T> = self.versions.keys().chain(other.versions.keys()).collect();
        
        for actor in all_actors {
            let v1 = self.get(actor);
            let v2 = other.get(actor);

            if v1 > v2 {
                self_has_greater = true;
            } else if v2 > v1 {
                other_has_greater = true;
            }

            // If both have greater elements, they are concurrent immediately.
            if self_has_greater && other_has_greater {
                return None;
            }
        }

        if !self_has_greater && !other_has_greater {
            Some(Ordering::Equal)
        } else if self_has_greater {
            // Self has some > and no <
            Some(Ordering::Greater)
        } else {
            // Other has some > and no <
            Some(Ordering::Less)
        }
    }
}

// --- usage example ---

fn main() {
    // 1. Initialise Node A and Node B
    let mut clock_a = VectorClock::new("Node A");
    let mut clock_b = VectorClock::new("Node B");

    // 2. Node A does some work
    clock_a.inc(); // A: {A:1}

    // 3. Node B does some work
    clock_b.inc(); // B: {B:1}

    // Check relationship: They are currently concurrent (neither knows about the other)
    assert_eq!(clock_a.partial_cmp(&clock_b), None);
    println!("Clock A and B are concurrent.");

    // 4. Node A sends a message to B (B merges A's clock)
    // Conceptually: B receives A's state
    clock_b.merge(&clock_a); // B: {A:1, B:1}
    clock_b.inc();           // B: {A:1, B:2}  (Increment after receive)

    // Check relationship: A is now causally "Before" B
    assert!(clock_a < clock_b);
    println!("Clock A happened before Clock B.");

    // 5. Comparison details
    println!("Clock A: {:?}", clock_a);
    println!("Clock B: {:?}", clock_b);
}