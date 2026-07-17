// src/greedoid/matroid.rs
// Matroid - Special greedoid where order doesn't matter
//
// Mathematical foundation from Edmonds (1970) and Lean Mathlib matroid library
// See: greedoid_matroid_notes.md for detailed mathematical background

use super::Greedoid;
use std::collections::HashSet;
use std::hash::Hash;

/// Matroid - Mathematical structure guaranteeing greedy optimality
///
/// A matroid M = (E, I) is a **special greedoid** where order doesn't matter.
/// The key difference is the **hereditary property** (stronger than accessibility).
///
/// # Axioms
///
/// 1. **Empty Independent**: ∅ ∈ I
/// 2. **Hereditary**: ∀A ∈ I, B ⊆ A → B ∈ I
///    - Every subset of an independent set is independent
///    - This is **STRONGER** than greedoid accessibility
/// 3. **Exchange**: ∀A,B ∈ I, |A| < |B| → ∃e ∈ B \ A: A ∪ {e} ∈ I
///
/// # Why Matroids are Special
///
/// Matroids are the **only structures** where greedy is provably optimal!
/// The hereditary property enables O(n log n) optimization (vs O(n²) for greedoids).
///
/// # Usage in Loom
///
/// Used in **Level 2 "Strategist"** for tactical code optimization.
/// Transformations can be applied in any order - only conflicts matter,
/// not sequence.
///
/// # Complexity
///
/// Matroid greedy: **O(n log n)**
/// - Sort once by weight: O(n log n)
/// - Scan linearly: O(n)
/// - This is why Level 2 can run automatically!
///
/// # References
///
/// - Edmonds (1970), "Matroid Intersection"
/// - Al-Hossami et al. (2025), Lean Mathlib matroid library
/// - greedoid_matroid_notes.md, Section 2
pub trait Matroid<E: Eq + Hash + Clone>: Greedoid<E> {
    /// Check if a set is independent (order-invariant)
    ///
    /// This is the fundamental matroid operation. Unlike greedoid's
    /// sequence-based feasibility, this checks **unordered sets**.
    ///
    /// # Hereditary Property
    ///
    /// If `is_independent(S)` returns true, then for ALL subsets T ⊆ S,
    /// `is_independent(T)` must also return true.
    fn is_independent(&self, set: &HashSet<E>) -> bool;

    /// Get the ground set (all elements this matroid is defined over)
    ///
    /// **P1 Refinement (Gemini)**: Matroid owns its ground set.
    /// This makes the trait API safer and more intuitive - the matroid
    /// becomes a self-contained "problem instance" rather than requiring
    /// external data to be passed in repeatedly.
    fn ground_set(&self) -> &[E];

    /// Get weight (delegates to Greedoid::value)
    ///
    /// Kept for clarity - same as value() from Greedoid trait.
    fn weight(&self, element: &E) -> f64 {
        self.value(element)
    }

    /// Override Greedoid's greedy_optimal with faster matroid algorithm
    ///
    /// **P1 Refinement**: This provides automatic polymorphic optimization.
    /// Any code using `Box<dyn Greedoid>` will transparently get O(n log n)
    /// performance if the underlying type is a Matroid.
    ///
    /// Delegates to `greedy_max_weight()` and converts the result to Vec.
    fn greedy_optimal(&self, _ground_set: &[E]) -> Vec<E> {
        self.greedy_max_weight().into_iter().collect()
    }

    // ===== P2: Axiom Verification Methods =====
    // These make tests cleaner and verification logic reusable

    /// Verify the hereditary property (Matroid Axiom 2)
    ///
    /// **P2 Refinement**: Reusable axiom verification for tests.
    ///
    /// Checks: If `set` is independent, then ALL subsets must be independent.
    ///
    /// Returns true if hereditary holds, false otherwise.
    ///
    /// # Example
    ///
    /// ```rust
    /// use Loom::greedoid::matroid::{Matroid, PartitionMatroid};
    /// use std::collections::HashSet;
    ///
    /// let matroid = PartitionMatroid::new(
    ///     vec![1, 2, 3],
    ///     vec![(HashSet::from([1, 2, 3]), 3)],
    ///     Box::new(|value| f64::from(*value)),
    /// );
    /// let set = HashSet::from([1, 2, 3]);
    /// assert!(matroid.verify_hereditary(&set));
    /// ```
    fn verify_hereditary(&self, set: &HashSet<E>) -> bool {
        if !self.is_independent(set) {
            return true; // Vacuously true if set is dependent
        }

        // Generate all subsets and check each one
        let elements: Vec<_> = set.iter().cloned().collect();
        let n = elements.len();

        // Iterate through all 2^n subsets using bit mask
        for mask in 0..(1 << n) {
            let mut subset = HashSet::new();
            for (i, elem) in elements.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    subset.insert(elem.clone());
                }
            }

            if !self.is_independent(&subset) {
                return false; // Hereditary violated
            }
        }

        true
    }

    /// Verify the exchange property (Matroid Axiom 3)
    ///
    /// **P2 Refinement**: Reusable axiom verification for tests.
    ///
    /// Checks: If |A| < |B| and both are independent,
    /// then ∃e ∈ B\A such that A ∪ {e} is independent.
    ///
    /// Returns true if exchange holds, false otherwise.
    ///
    /// # Example
    ///
    /// ```rust
    /// use Loom::greedoid::matroid::{Matroid, PartitionMatroid};
    /// use std::collections::HashSet;
    ///
    /// let matroid = PartitionMatroid::new(
    ///     vec![1, 2, 3, 4, 5],
    ///     vec![(HashSet::from([1, 2, 3, 4, 5]), 5)],
    ///     Box::new(|value| f64::from(*value)),
    /// );
    /// let set_a = HashSet::from([1, 2]);
    /// let set_b = HashSet::from([3, 4, 5]);
    /// assert!(matroid.verify_exchange(&set_a, &set_b));
    /// ```
    fn verify_exchange(&self, set_a: &HashSet<E>, set_b: &HashSet<E>) -> bool {
        // Preconditions
        if !self.is_independent(set_a) || !self.is_independent(set_b) {
            return true; // Vacuously true if either is dependent
        }

        if set_a.len() >= set_b.len() {
            return true; // Axiom only applies when |A| < |B|
        }

        // Must find element from B\A that can be added to A
        for e in set_b.difference(set_a) {
            let mut augmented = set_a.clone();
            augmented.insert(e.clone());
            if self.is_independent(&augmented) {
                return true; // Found valid exchange element
            }
        }

        false // No valid exchange element found - axiom violated
    }

    // ===== End Axiom Verification =====

    /// Optimized greedy for matroids - O(n log n)
    ///
    /// **P1 Refinement (Gemini)**: No longer takes ground_set argument.
    /// The matroid owns its ground set, making this API cleaner and safer.
    ///
    /// Returns an unordered set (HashSet) of maximum-weight independent elements.
    /// The `greedy_optimal()` method delegates here and converts to Vec.
    ///
    /// # Algorithm
    ///
    /// 1. Sort elements by weight (descending) - O(n log n)
    /// 2. For each element in sorted order:
    ///    - If current_set ∪ {element} is independent, add it
    /// 3. Return set
    ///
    /// # Optimality Guarantee
    ///
    /// This algorithm is **provably optimal** for matroids due to the
    /// exchange axiom. No other polynomial algorithm can do better!
    ///
    /// # Complexity
    ///
    /// - Sorting: O(n log n)
    /// - Independence checks: O(n · T_I) where T_I = independence test time
    /// - For PartitionMatroid: T_I = O(1), so **total O(n log n)**
    fn greedy_max_weight(&self) -> HashSet<E> {
        // Sort by weight (descending) - O(n log n)
        let mut sorted = self.ground_set().to_vec();
        sorted.sort_by(|a, b| {
            let wa = self.weight(a);
            let wb = self.weight(b);
            wb.partial_cmp(&wa).unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut solution = HashSet::new();

        // Greedy selection - O(n) iterations
        for element in sorted {
            let mut test_set = solution.clone();
            test_set.insert(element.clone());

            if self.is_independent(&test_set) {
                solution.insert(element);
            }
        }

        solution
    }

    /// Compute rank of a set (size of maximal independent subset)
    ///
    /// The rank function is fundamental to matroid theory.
    /// For optimization: rank(S) tells us how many elements from S
    /// can be in an optimal solution.
    fn rank(&self, set: &HashSet<E>) -> usize {
        let mut max_independent = HashSet::new();

        for element in set {
            let mut test = max_independent.clone();
            test.insert(element.clone());
            if self.is_independent(&test) {
                max_independent.insert(element.clone());
            }
        }

        max_independent.len()
    }

    /// Verify axiom 1: ∅ ∈ I
    fn verify_empty_independent(&self) -> bool {
        self.is_independent(&HashSet::new())
    }

    // P2: verify_hereditary is now a default trait method
}

/// Partition Matroid - Key structure for transformation conflict resolution
///
/// Ground set partitioned into disjoint sets. Independent sets have
/// at most k_i elements from partition i.
///
/// # For Loom
///
/// Models **conflicting transformations**:
/// - Partition i = all transformations at PCG node i
/// - k_i = 1 (at most one transformation per node)
/// - Ensures no conflicts in selected transformation set
///
/// # Why It's a Matroid
///
/// 1. **Hereditary**: If S satisfies partition constraints, so does any T ⊆ S ✓
/// 2. **Exchange**: Can always exchange elements between partitions ✓
///
/// # Complexity
///
/// - `is_independent()`: O(partitions) = O(num_nodes_with_transforms)
/// - For typical code: O(1) per check
/// - Greedy: O(n log n) total
///
/// # Example
///
/// ```
/// // Three transformations at node 0: {a, b, c}
/// // Two transformations at node 1: {d, e}
/// use std::collections::HashSet;
/// use Loom::greedoid::matroid::PartitionMatroid;
///
/// let partitions = vec![
///     (HashSet::from(['a', 'b', 'c']), 1),
///     (HashSet::from(['d', 'e']), 1),
/// ];
///
/// // Independent: {a, d}, {b, e}, {c}
/// // NOT independent: {a, b}, {a, b, c}, {d, e}
/// ```
pub struct PartitionMatroid<E: Eq + Hash + Clone> {
    ground_set: Vec<E>,
    partitions: Vec<(HashSet<E>, usize)>, // (elements, max_size)
    weight_fn: Box<dyn Fn(&E) -> f64>,
}

impl<E: Eq + Hash + Clone> PartitionMatroid<E> {
    /// Create a new partition matroid
    ///
    /// # Arguments
    ///
    /// * `ground_set` - All available elements
    /// * `partitions` - List of (partition, max_size) pairs
    /// * `weight_fn` - Function assigning weight to each element
    ///
    /// # Example
    ///
    /// ```rust
    /// use Loom::greedoid::matroid::PartitionMatroid;
    /// use std::collections::HashSet;
    ///
    /// let matroid = PartitionMatroid::new(
    ///     vec!['a', 'b', 'c'],
    ///     vec![(HashSet::from(['a', 'b']), 1), (HashSet::from(['c']), 1)],
    ///     Box::new(|value| match value {
    ///         'a' => 1.0,
    ///         'b' => 2.0,
    ///         'c' => 3.0,
    ///         _ => 0.0,
    ///     }),
    /// );
    /// ```
    pub fn new(
        ground_set: Vec<E>,
        partitions: Vec<(HashSet<E>, usize)>,
        weight_fn: Box<dyn Fn(&E) -> f64>,
    ) -> Self {
        Self {
            ground_set,
            partitions,
            weight_fn,
        }
    }
}

// Implement Greedoid (required by Matroid supertrait)
impl<E: Eq + Hash + Clone> Greedoid<E> for PartitionMatroid<E> {
    fn is_feasible(&self, sequence: &[E]) -> bool {
        // For matroids, order doesn't matter - convert to set
        let set: HashSet<E> = sequence.iter().cloned().collect();
        self.is_independent(&set)
    }

    fn value(&self, element: &E) -> f64 {
        (self.weight_fn)(element)
    }
}

// Implement Matroid
impl<E: Eq + Hash + Clone> Matroid<E> for PartitionMatroid<E> {
    fn is_independent(&self, set: &HashSet<E>) -> bool {
        // Check each partition constraint - O(partitions)
        for (partition, max_size) in &self.partitions {
            let count = set.intersection(partition).count();
            if count > *max_size {
                return false;
            }
        }
        true
    }

    fn ground_set(&self) -> &[E] {
        &self.ground_set
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_partition_matroid_transformation_conflicts() {
        // Scenario: 3 transformations at node 0, 2 at node 1
        // Can select at most 1 from each node
        let ground_set = vec!['a', 'b', 'c', 'd', 'e'];
        let partitions = vec![
            (HashSet::from(['a', 'b', 'c']), 1), // Node 0: max 1
            (HashSet::from(['d', 'e']), 1),      // Node 1: max 1
        ];

        let matroid = PartitionMatroid::new(
            ground_set.clone(),
            partitions,
            Box::new(|&c| match c {
                'a' => 1.0,
                'b' => 2.0,
                'c' => 3.0,
                'd' => 4.0,
                'e' => 5.0,
                _ => 0.0,
            }),
        );

        let solution = matroid.greedy_max_weight();

        // Should select best from each partition: {c, e}
        assert_eq!(solution.len(), 2);
        assert!(
            solution.contains(&'c'),
            "Should select 'c' (best from node 0)"
        );
        assert!(
            solution.contains(&'e'),
            "Should select 'e' (best from node 1)"
        );

        // Total weight should be 3.0 + 5.0 = 8.0
        let total_weight: f64 = solution.iter().map(|e| matroid.weight(e)).sum();
        assert_eq!(total_weight, 8.0);
    }

    #[test]
    fn test_matroid_empty_independent() {
        let matroid = PartitionMatroid::new(
            vec![1, 2, 3],
            vec![(HashSet::from([1, 2, 3]), 2)],
            Box::new(|&x| x as f64),
        );

        assert!(
            matroid.verify_empty_independent(),
            "Empty set must be independent (axiom 1)"
        );
    }

    #[test]
    fn test_matroid_hereditary_property() {
        // CRITICAL: Verify hereditary axiom (P2: now using trait method)
        // If A is independent, ALL subsets of A must be independent
        let matroid = PartitionMatroid::new(
            vec![1, 2, 3, 4],
            vec![(HashSet::from([1, 2, 3, 4]), 3)],
            Box::new(|&x| x as f64),
        );

        let independent_set = HashSet::from([1, 2, 3]);
        assert!(matroid.is_independent(&independent_set));

        // P2: Use trait method for verification
        assert!(
            matroid.verify_hereditary(&independent_set),
            "Hereditary property violated for set {:?}",
            independent_set
        );
    }

    #[test]
    fn test_matroid_exchange_axiom() {
        // Exchange: |A| < |B|, A,B independent => ∃e ∈ B\A: A ∪ {e} independent
        let matroid = PartitionMatroid::new(
            vec![1, 2, 3, 4, 5],
            vec![(HashSet::from([1, 2, 3, 4, 5]), 4)],
            Box::new(|&x| x as f64),
        );

        let set_a = HashSet::from([1, 2]);
        let set_b = HashSet::from([3, 4, 5]);

        assert!(matroid.is_independent(&set_a));
        assert!(matroid.is_independent(&set_b));
        assert!(set_a.len() < set_b.len());

        // P2: Use trait method for verification
        assert!(
            matroid.verify_exchange(&set_a, &set_b),
            "Exchange axiom violated: no element from B can augment A"
        );
    }

    #[test]
    fn test_partition_matroid_respects_partitions() {
        let ground_set = vec![1, 2, 3, 4, 5, 6];
        let partitions = vec![
            (HashSet::from([1, 2, 3]), 2), // Partition 1: max 2
            (HashSet::from([4, 5, 6]), 1), // Partition 2: max 1
        ];

        let matroid = PartitionMatroid::new(ground_set, partitions, Box::new(|&x| x as f64));

        // Valid: 2 from partition 1, 1 from partition 2
        assert!(matroid.is_independent(&HashSet::from([1, 2, 4])));

        // Invalid: 3 from partition 1 (exceeds max)
        assert!(!matroid.is_independent(&HashSet::from([1, 2, 3, 4])));

        // Invalid: 2 from partition 2 (exceeds max)
        assert!(!matroid.is_independent(&HashSet::from([1, 4, 5])));
    }

    #[test]
    fn test_matroid_greedy_optimality() {
        // Verify greedy produces optimal solution
        let ground_set = vec![1, 2, 3, 4, 5];
        let partitions = vec![(HashSet::from([1, 2, 3, 4, 5]), 3)];

        let matroid =
            PartitionMatroid::new(ground_set.clone(), partitions, Box::new(|&x| x as f64));

        let solution = matroid.greedy_max_weight();

        // Should select 3 highest: {3, 4, 5}
        assert_eq!(solution.len(), 3);
        assert!(solution.contains(&3));
        assert!(solution.contains(&4));
        assert!(solution.contains(&5));

        // Total weight should be 12 (3 + 4 + 5)
        let total_weight: f64 = solution.iter().map(|&e| e as f64).sum();
        assert_eq!(total_weight, 12.0);
    }

    #[test]
    fn test_matroid_rank() {
        let matroid = PartitionMatroid::new(
            vec![1, 2, 3, 4],
            vec![(HashSet::from([1, 2, 3, 4]), 2)],
            Box::new(|&x| x as f64),
        );

        let set = HashSet::from([1, 2, 3, 4]);
        let rank = matroid.rank(&set);

        // Rank should be 2 (max independent subset size)
        assert_eq!(rank, 2);
    }

    #[test]
    fn test_matroid_optimized_algorithm_faster() {
        // Conceptual test: matroid greedy should be O(n log n)
        // while greedoid greedy is O(n²)
        //
        // For PartitionMatroid, is_independent is O(partitions) ≈ O(1)
        // So greedy_max_weight is O(n log n) vs greedy_optimal O(n²)

        let ground_set: Vec<_> = (1..=100).collect();
        let partition = (HashSet::from_iter(1..=100), 50);

        let matroid =
            PartitionMatroid::new(ground_set.clone(), vec![partition], Box::new(|&x| x as f64));

        // Both should produce same result (top 50 elements)
        let matroid_result = matroid.greedy_max_weight();

        assert_eq!(matroid_result.len(), 50);

        // Verify all selected elements are >= 51
        for &e in &matroid_result {
            assert!(e >= 51, "Should select top 50 elements");
        }
    }
}
