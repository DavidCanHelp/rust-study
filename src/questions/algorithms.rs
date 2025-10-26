// ============================================================================
// Algorithm Interview Questions
// ============================================================================
// This module contains classic algorithms: searching, sorting, and graph traversal.
// Each demonstrates fundamental algorithmic techniques.

use crate::questions::Question;

/// Returns all algorithm questions
pub fn get_questions() -> Vec<Question> {
    vec![
        Question::new(
            "Binary Search",
            "Find element in sorted array - O(log n)",
            run_binary_search,
        ),
        Question::new(
            "QuickSort",
            "Divide-and-conquer sorting - O(n log n)",
            run_quicksort,
        ),
        Question::new(
            "MergeSort",
            "Stable divide-and-conquer sorting",
            run_mergesort,
        ),
        Question::new(
            "BFS",
            "Breadth-first graph traversal",
            run_bfs,
        ),
        Question::new(
            "DFS",
            "Depth-first graph traversal",
            run_dfs,
        ),
    ]
}

// ============================================================================
// BINARY SEARCH
// ============================================================================
// PROBLEM: Find the position of a target value in a sorted array
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Start with pointers at the beginning and end of array
// 2. Find the middle element
// 3. If middle == target: found it!
// 4. If middle < target: search right half
// 5. If middle > target: search left half
// 6. Repeat until found or no elements left
//
// WHY IT'S FAST:
// We eliminate half the search space each iteration!
// This gives us O(log n) time complexity.
//
// RUST CONCEPTS:
// - Slices: &[T] for borrowing part of an array
// - Integer division: Always rounds down
// - Comparison: Ordering enum (Less, Equal, Greater)

fn run_binary_search() -> String {
    let mut output = String::from("Binary Search:\n\n");

    let arr = vec![1, 3, 5, 7, 9, 11, 13, 15, 17, 19];
    output.push_str(&format!("Sorted array: {:?}\n\n", arr));

    let targets = vec![7, 15, 2, 20];

    for target in targets {
        match binary_search(&arr, target) {
            Some(index) => {
                output.push_str(&format!(
                    "Search for {}: Found at index {} ✓\n",
                    target, index
                ));
            }
            None => {
                output.push_str(&format!("Search for {}: Not found ✗\n", target));
            }
        }
    }

    output.push_str("\nHow it works:\n");
    output.push_str("1. Start with left=0, right=length-1\n");
    output.push_str("2. Find middle = (left + right) / 2\n");
    output.push_str("3. Compare middle with target\n");
    output.push_str("4. Eliminate half the array\n");
    output.push_str("5. Repeat until found or exhausted\n\n");
    output.push_str("Time Complexity: O(log n)\n");
    output.push_str("Space Complexity: O(1)");

    output
}

/// Binary search implementation
///
/// STEP-BY-STEP:
/// 1. Initialize left and right pointers
/// 2. While there are elements to check:
///    a. Calculate middle index
///    b. Compare middle element with target
///    c. Adjust pointers based on comparison
/// 3. Return None if not found
fn binary_search(arr: &[i32], target: i32) -> Option<usize> {
    let mut left = 0;
    let mut right = arr.len();

    // Continue while there are elements to check
    // When left == right, we've exhausted the search space
    while left < right {
        // Calculate middle index
        // This won't overflow because we're using modern Rust's checked arithmetic
        let mid = left + (right - left) / 2;

        // Compare middle element with target
        match arr[mid].cmp(&target) {
            std::cmp::Ordering::Equal => return Some(mid), // Found it!
            std::cmp::Ordering::Less => left = mid + 1,    // Target is in right half
            std::cmp::Ordering::Greater => right = mid,    // Target is in left half
        }
    }

    None // Not found
}

// ============================================================================
// QUICKSORT
// ============================================================================
// PROBLEM: Sort an array in-place using divide-and-conquer
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Pick a "pivot" element (often the last element)
// 2. Partition: Move all elements smaller than pivot to the left,
//    all elements larger to the right
// 3. Recursively sort the left and right partitions
// 4. Base case: Arrays of size 0 or 1 are already sorted
//
// WHY IT'S FAST:
// Average case O(n log n), but worst case O(n²) if pivot is poorly chosen
//
// RUST CONCEPTS:
// - Mutable slices: &mut [T] allows in-place modification
// - Swap: Efficiently exchange two elements
// - Recursion: Function calls itself

fn run_quicksort() -> String {
    let mut output = String::from("QuickSort (Divide and Conquer):\n\n");

    let mut arr = vec![64, 34, 25, 12, 22, 11, 90, 88, 45, 50];
    output.push_str(&format!("Original: {:?}\n", arr));

    quicksort(&mut arr);
    output.push_str(&format!("Sorted:   {:?}\n\n", arr));

    output.push_str("How it works:\n");
    output.push_str("1. Choose a pivot (last element)\n");
    output.push_str("2. Partition: move smaller elements left, larger right\n");
    output.push_str("3. Recursively sort left and right partitions\n");
    output.push_str("4. Base case: array of size ≤ 1 is sorted\n\n");
    output.push_str("Time Complexity: O(n log n) average, O(n²) worst\n");
    output.push_str("Space Complexity: O(log n) for recursion stack\n");
    output.push_str("In-place: Yes");

    output
}

/// QuickSort implementation
///
/// STEP-BY-STEP:
/// 1. Base case: if array has 0 or 1 elements, it's sorted
/// 2. Partition the array around a pivot
/// 3. Recursively sort left and right parts
fn quicksort(arr: &mut [i32]) {
    // Base case: arrays of length 0 or 1 are already sorted
    if arr.len() <= 1 {
        return;
    }

    // Partition and get the pivot index
    let pivot_index = partition(arr);

    // Recursively sort left and right parts
    // (excluding the pivot itself, which is now in the correct position)
    quicksort(&mut arr[..pivot_index]);
    quicksort(&mut arr[pivot_index + 1..]);
}

/// Partitions array around a pivot (last element)
///
/// LOMUTO PARTITION SCHEME:
/// 1. Choose last element as pivot
/// 2. Keep track of where to place next small element (i)
/// 3. Scan through array, swapping small elements to the left
/// 4. Finally, place pivot in its correct position
fn partition(arr: &mut [i32]) -> usize {
    let len = arr.len();
    let pivot = arr[len - 1]; // Choose last element as pivot
    let mut i = 0; // Position for next element smaller than pivot

    // Scan through all elements except the pivot
    for j in 0..len - 1 {
        if arr[j] <= pivot {
            // This element is smaller than or equal to pivot
            // Swap it to the "smaller elements" section
            arr.swap(i, j);
            i += 1;
        }
    }

    // Place pivot in its final position (between smaller and larger elements)
    arr.swap(i, len - 1);

    i // Return pivot's final index
}

// ============================================================================
// MERGESORT
// ============================================================================
// PROBLEM: Sort an array using stable divide-and-conquer
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Divide array into two halves
// 2. Recursively sort each half
// 3. Merge the two sorted halves
// 4. Base case: Arrays of size 1 are already sorted
//
// WHY IT'S GOOD:
// - Guaranteed O(n log n) time (even worst case!)
// - Stable: preserves relative order of equal elements
// - Predictable performance
//
// TRADE-OFF:
// Requires O(n) extra space for merging

fn run_mergesort() -> String {
    let mut output = String::from("MergeSort (Stable Divide and Conquer):\n\n");

    let arr = vec![64, 34, 25, 12, 22, 11, 90, 88, 45, 50];
    output.push_str(&format!("Original: {:?}\n", arr));

    let sorted = mergesort(arr);
    output.push_str(&format!("Sorted:   {:?}\n\n", sorted));

    output.push_str("How it works:\n");
    output.push_str("1. Divide array into two halves\n");
    output.push_str("2. Recursively sort each half\n");
    output.push_str("3. Merge the sorted halves\n");
    output.push_str("4. Base case: single element is sorted\n\n");
    output.push_str("Time Complexity: O(n log n) guaranteed\n");
    output.push_str("Space Complexity: O(n)\n");
    output.push_str("Stable: Yes (preserves relative order)");

    output
}

/// MergeSort implementation
///
/// STEP-BY-STEP:
/// 1. Base case: if array has 0 or 1 elements, return it
/// 2. Split array into two halves
/// 3. Recursively sort each half
/// 4. Merge the sorted halves
fn mergesort(arr: Vec<i32>) -> Vec<i32> {
    // Base case: arrays of length 0 or 1 are already sorted
    if arr.len() <= 1 {
        return arr;
    }

    // Find the middle point
    let mid = arr.len() / 2;

    // Split into two halves
    let left = arr[..mid].to_vec();
    let right = arr[mid..].to_vec();

    // Recursively sort each half
    let sorted_left = mergesort(left);
    let sorted_right = mergesort(right);

    // Merge the sorted halves
    merge(sorted_left, sorted_right)
}

/// Merges two sorted arrays into one sorted array
///
/// STEP-BY-STEP:
/// 1. Create result array
/// 2. Use two pointers (one for each array)
/// 3. Compare elements and take the smaller one
/// 4. Append any remaining elements
fn merge(left: Vec<i32>, right: Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    let mut i = 0; // Index for left array
    let mut j = 0; // Index for right array

    // Compare elements from both arrays and take the smaller one
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            result.push(left[i]);
            i += 1;
        } else {
            result.push(right[j]);
            j += 1;
        }
    }

    // Append any remaining elements from left
    while i < left.len() {
        result.push(left[i]);
        i += 1;
    }

    // Append any remaining elements from right
    while j < right.len() {
        result.push(right[j]);
        j += 1;
    }

    result
}

// ============================================================================
// BREADTH-FIRST SEARCH (BFS)
// ============================================================================
// PROBLEM: Traverse a graph level by level
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Start at the root node
// 2. Visit all neighbors of the root
// 3. Then visit all neighbors of those neighbors
// 4. Continue level by level
// 5. Use a queue to track which nodes to visit next
//
// USE CASES:
// - Shortest path in unweighted graph
// - Level-order tree traversal
// - Web crawling

fn run_bfs() -> String {
    let mut output = String::from("Breadth-First Search (BFS):\n\n");

    // Create a sample graph (adjacency list representation)
    // Graph:    0
    //          / \
    //         1   2
    //        / \   \
    //       3   4   5
    let graph = vec![
        vec![1, 2],    // 0 is connected to 1, 2
        vec![0, 3, 4], // 1 is connected to 0, 3, 4
        vec![0, 5],    // 2 is connected to 0, 5
        vec![1],       // 3 is connected to 1
        vec![1],       // 4 is connected to 1
        vec![2],       // 5 is connected to 2
    ];

    output.push_str("Graph structure:\n");
    output.push_str("       0\n");
    output.push_str("      / \\\n");
    output.push_str("     1   2\n");
    output.push_str("    / \\   \\\n");
    output.push_str("   3   4   5\n\n");

    let visited_order = bfs(&graph, 0);
    output.push_str(&format!("BFS traversal from node 0: {:?}\n\n", visited_order));

    output.push_str("How it works:\n");
    output.push_str("1. Use a queue (FIFO)\n");
    output.push_str("2. Start with root in queue\n");
    output.push_str("3. While queue not empty:\n");
    output.push_str("   - Dequeue a node\n");
    output.push_str("   - Visit it\n");
    output.push_str("   - Enqueue all unvisited neighbors\n\n");
    output.push_str("Time Complexity: O(V + E) where V=vertices, E=edges\n");
    output.push_str("Space Complexity: O(V)");

    output
}

/// BFS implementation
///
/// STEP-BY-STEP:
/// 1. Create a queue and add the starting node
/// 2. Mark the starting node as visited
/// 3. While queue is not empty:
///    a. Remove a node from queue
///    b. Process it (add to result)
///    c. Add all unvisited neighbors to queue
fn bfs(graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    use std::collections::VecDeque;

    let mut visited = vec![false; graph.len()];
    let mut queue = VecDeque::new();
    let mut result = Vec::new();

    // Start with the initial node
    queue.push_back(start);
    visited[start] = true;

    while let Some(node) = queue.pop_front() {
        // Visit this node
        result.push(node);

        // Add all unvisited neighbors to queue
        for &neighbor in &graph[node] {
            if !visited[neighbor] {
                visited[neighbor] = true;
                queue.push_back(neighbor);
            }
        }
    }

    result
}

// ============================================================================
// DEPTH-FIRST SEARCH (DFS)
// ============================================================================
// PROBLEM: Traverse a graph by going as deep as possible before backtracking
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Start at a node
// 2. Explore as far as possible along each branch
// 3. Backtrack when you hit a dead end
// 4. Use recursion (or a stack) to track the path
//
// USE CASES:
// - Detecting cycles
// - Topological sorting
// - Solving mazes
// - Finding connected components

fn run_dfs() -> String {
    let mut output = String::from("Depth-First Search (DFS):\n\n");

    // Same graph as BFS example
    let graph = vec![
        vec![1, 2],    // 0 is connected to 1, 2
        vec![0, 3, 4], // 1 is connected to 0, 3, 4
        vec![0, 5],    // 2 is connected to 0, 5
        vec![1],       // 3 is connected to 1
        vec![1],       // 4 is connected to 1
        vec![2],       // 5 is connected to 2
    ];

    output.push_str("Graph structure:\n");
    output.push_str("       0\n");
    output.push_str("      / \\\n");
    output.push_str("     1   2\n");
    output.push_str("    / \\   \\\n");
    output.push_str("   3   4   5\n\n");

    let visited_order = dfs(&graph, 0);
    output.push_str(&format!("DFS traversal from node 0: {:?}\n\n", visited_order));

    output.push_str("How it works:\n");
    output.push_str("1. Use recursion (or stack)\n");
    output.push_str("2. Mark current node as visited\n");
    output.push_str("3. For each unvisited neighbor:\n");
    output.push_str("   - Recursively visit it\n");
    output.push_str("4. Backtrack when all neighbors visited\n\n");
    output.push_str("Time Complexity: O(V + E) where V=vertices, E=edges\n");
    output.push_str("Space Complexity: O(V) for recursion stack");

    output
}

/// DFS implementation (recursive)
fn dfs(graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![false; graph.len()];
    let mut result = Vec::new();

    dfs_helper(graph, start, &mut visited, &mut result);

    result
}

/// Recursive helper for DFS
///
/// STEP-BY-STEP:
/// 1. Mark current node as visited
/// 2. Add it to result
/// 3. For each neighbor:
///    - If not visited, recursively visit it
fn dfs_helper(
    graph: &[Vec<usize>],
    node: usize,
    visited: &mut [bool],
    result: &mut Vec<usize>,
) {
    // Mark this node as visited
    visited[node] = true;
    result.push(node);

    // Recursively visit all unvisited neighbors
    for &neighbor in &graph[node] {
        if !visited[neighbor] {
            dfs_helper(graph, neighbor, visited, result);
        }
    }
}
