// ============================================================================
// Data Structure Interview Questions
// ============================================================================
// This module demonstrates common data structures and their operations.
// Perfect for understanding how data structures work internally.

use crate::questions::Question;

/// Returns all data structure questions
pub fn get_questions() -> Vec<Question> {
    vec![
        Question::new(
            "Linked List",
            "Implement a singly linked list",
            run_linked_list,
        ),
        Question::new(
            "Binary Tree Traversal",
            "In-order, pre-order, post-order",
            run_tree_traversal,
        ),
        Question::new(
            "Stack",
            "Stack implementation with push/pop",
            run_stack,
        ),
        Question::new(
            "Queue",
            "Queue implementation with enqueue/dequeue",
            run_queue,
        ),
        Question::new(
            "Valid Parentheses",
            "Check if brackets are balanced",
            run_valid_parentheses,
        ),
    ]
}

// ============================================================================
// LINKED LIST
// ============================================================================
// PROBLEM: Implement a singly linked list with basic operations
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Define a Node struct (data + pointer to next node)
// 2. Define a LinkedList struct (pointer to head)
// 3. Implement: push (add to front), pop (remove from front), display
//
// RUST CONCEPTS:
// - Box<T>: Heap allocation for recursive types
// - Option<T>: Represents nullable pointers (None = null)
// - Ownership: Each node owns the next node
// - Pattern matching: match and if let for Option handling

fn run_linked_list() -> String {
    let mut output = String::from("Singly Linked List Implementation:\n\n");

    // Create a new linked list
    let mut list = LinkedList::new();

    output.push_str("Operations:\n");
    output.push_str("1. Push 10\n");
    list.push(10);

    output.push_str("2. Push 20\n");
    list.push(20);

    output.push_str("3. Push 30\n");
    list.push(30);

    output.push_str(&format!("\nCurrent list: {}\n\n", list.display()));

    output.push_str("4. Pop\n");
    if let Some(val) = list.pop() {
        output.push_str(&format!("   Popped: {}\n", val));
    }

    output.push_str(&format!("\nFinal list: {}\n\n", list.display()));

    output.push_str("Key Concepts:\n");
    output.push_str("- Box<T> for heap allocation\n");
    output.push_str("- Option<T> for nullable pointers\n");
    output.push_str("- Pattern matching for safe pointer access\n");

    output
}

/// Node in a singly linked list
///
/// STRUCTURE:
/// Each node contains:
/// - data: The value stored in this node
/// - next: A pointer to the next node (or None if this is the last node)
///
/// WHY Box<Node>?
/// Without Box, this would be infinitely sized (a Node contains a Node contains a Node...)
/// Box puts the next node on the heap, making this finite-sized.
struct Node {
    data: i32,
    next: Option<Box<Node>>, // Option = might be None, Box = heap-allocated
}

/// Singly linked list
struct LinkedList {
    head: Option<Box<Node>>, // The first node, or None if list is empty
}

impl LinkedList {
    /// Creates a new empty linked list
    fn new() -> Self {
        Self { head: None }
    }

    /// Adds a new element to the front of the list
    ///
    /// STEP-BY-STEP:
    /// 1. Create a new node with the given data
    /// 2. Make its 'next' point to the current head
    /// 3. Make this new node the new head
    fn push(&mut self, data: i32) {
        let new_node = Box::new(Node {
            data,
            next: self.head.take(), // take() moves the old head out
        });
        self.head = Some(new_node);
    }

    /// Removes and returns the front element
    ///
    /// STEP-BY-STEP:
    /// 1. Take the head node (leaving None in its place)
    /// 2. Extract its data and next pointer
    /// 3. Make next the new head
    /// 4. Return the data
    fn pop(&mut self) -> Option<i32> {
        self.head.take().map(|node| {
            self.head = node.next;
            node.data
        })
    }

    /// Returns a string representation of the list
    fn display(&self) -> String {
        let mut result = String::from("[");
        let mut current = &self.head;

        while let Some(node) = current {
            result.push_str(&node.data.to_string());
            current = &node.next;
            if current.is_some() {
                result.push_str(" -> ");
            }
        }

        result.push(']');
        result
    }
}

// ============================================================================
// BINARY TREE TRAVERSAL
// ============================================================================
// PROBLEM: Implement a binary tree and three traversal methods
//
// TRAVERSAL TYPES:
// - In-order: Left, Root, Right (gives sorted order for BST)
// - Pre-order: Root, Left, Right (useful for copying tree)
// - Post-order: Left, Right, Root (useful for deletion)
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Define TreeNode struct (data, left child, right child)
// 2. For each traversal, use recursion in different order
// 3. Collect results in a vector

fn run_tree_traversal() -> String {
    let mut output = String::from("Binary Tree Traversal:\n\n");

    // Create a sample tree:
    //       4
    //      / \
    //     2   6
    //    / \ / \
    //   1  3 5  7
    let tree = TreeNode::new(
        4,
        Some(Box::new(TreeNode::new(
            2,
            Some(Box::new(TreeNode::leaf(1))),
            Some(Box::new(TreeNode::leaf(3))),
        ))),
        Some(Box::new(TreeNode::new(
            6,
            Some(Box::new(TreeNode::leaf(5))),
            Some(Box::new(TreeNode::leaf(7))),
        ))),
    );

    output.push_str("Tree structure:\n");
    output.push_str("       4\n");
    output.push_str("      / \\\n");
    output.push_str("     2   6\n");
    output.push_str("    / \\ / \\\n");
    output.push_str("   1  3 5  7\n\n");

    output.push_str(&format!(
        "In-order (Left, Root, Right):   {:?}\n",
        tree.inorder()
    ));
    output.push_str(&format!(
        "Pre-order (Root, Left, Right):  {:?}\n",
        tree.preorder()
    ));
    output.push_str(&format!(
        "Post-order (Left, Right, Root): {:?}\n\n",
        tree.postorder()
    ));

    output.push_str("Time Complexity: O(n) for all traversals\n");
    output.push_str("Space Complexity: O(h) for recursion stack (h = height)");

    output
}

/// A node in a binary tree
struct TreeNode {
    data: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
}

impl TreeNode {
    /// Creates a new tree node with children
    fn new(data: i32, left: Option<Box<TreeNode>>, right: Option<Box<TreeNode>>) -> Self {
        Self { data, left, right }
    }

    /// Creates a leaf node (no children)
    fn leaf(data: i32) -> Self {
        Self {
            data,
            left: None,
            right: None,
        }
    }

    /// In-order traversal: Left -> Root -> Right
    ///
    /// STEP-BY-STEP:
    /// 1. Recursively traverse left subtree
    /// 2. Visit root (add to result)
    /// 3. Recursively traverse right subtree
    fn inorder(&self) -> Vec<i32> {
        let mut result = Vec::new();

        // Traverse left
        if let Some(left) = &self.left {
            result.extend(left.inorder());
        }

        // Visit root
        result.push(self.data);

        // Traverse right
        if let Some(right) = &self.right {
            result.extend(right.inorder());
        }

        result
    }

    /// Pre-order traversal: Root -> Left -> Right
    fn preorder(&self) -> Vec<i32> {
        let mut result = Vec::new();

        // Visit root first
        result.push(self.data);

        // Then left
        if let Some(left) = &self.left {
            result.extend(left.preorder());
        }

        // Then right
        if let Some(right) = &self.right {
            result.extend(right.preorder());
        }

        result
    }

    /// Post-order traversal: Left -> Right -> Root
    fn postorder(&self) -> Vec<i32> {
        let mut result = Vec::new();

        // Left first
        if let Some(left) = &self.left {
            result.extend(left.postorder());
        }

        // Then right
        if let Some(right) = &self.right {
            result.extend(right.postorder());
        }

        // Root last
        result.push(self.data);

        result
    }
}

// ============================================================================
// STACK
// ============================================================================
// PROBLEM: Implement a stack (LIFO - Last In First Out)
//
// HOW TO SOLVE FROM SCRATCH:
// In Rust, Vec<T> already provides stack operations!
// - push() adds to the end
// - pop() removes from the end
//
// We'll create a wrapper to demonstrate the Stack interface

fn run_stack() -> String {
    let mut output = String::from("Stack (LIFO - Last In First Out):\n\n");

    let mut stack = Stack::new();

    output.push_str("Operations:\n");
    output.push_str("1. Push 10\n");
    stack.push(10);

    output.push_str("2. Push 20\n");
    stack.push(20);

    output.push_str("3. Push 30\n");
    stack.push(30);

    output.push_str(&format!("\nStack: {:?}\n", stack.items));
    output.push_str(&format!("Top (peek): {:?}\n\n", stack.peek()));

    output.push_str("4. Pop\n");
    if let Some(val) = stack.pop() {
        output.push_str(&format!("   Popped: {}\n", val));
    }

    output.push_str(&format!("\nFinal stack: {:?}\n", stack.items));
    output.push_str(&format!("Size: {}\n\n", stack.size()));

    output.push_str("Use cases: Function call stack, undo/redo, expression evaluation\n");
    output.push_str("Time Complexity: O(1) for push, pop, peek");

    output
}

/// Stack implementation using Vec
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Self { items: Vec::new() }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    fn size(&self) -> usize {
        self.items.len()
    }
}

// ============================================================================
// QUEUE
// ============================================================================
// PROBLEM: Implement a queue (FIFO - First In First Out)
//
// HOW TO SOLVE FROM SCRATCH:
// Use VecDeque (double-ended queue) for efficient operations at both ends
// - push_back() adds to the back
// - pop_front() removes from the front

fn run_queue() -> String {
    use std::collections::VecDeque;

    let mut output = String::from("Queue (FIFO - First In First Out):\n\n");

    let mut queue: VecDeque<i32> = VecDeque::new();

    output.push_str("Operations:\n");
    output.push_str("1. Enqueue 10\n");
    queue.push_back(10);

    output.push_str("2. Enqueue 20\n");
    queue.push_back(20);

    output.push_str("3. Enqueue 30\n");
    queue.push_back(30);

    output.push_str(&format!("\nQueue: {:?}\n", queue));
    output.push_str(&format!("Front (peek): {:?}\n\n", queue.front()));

    output.push_str("4. Dequeue\n");
    if let Some(val) = queue.pop_front() {
        output.push_str(&format!("   Dequeued: {}\n", val));
    }

    output.push_str(&format!("\nFinal queue: {:?}\n", queue));
    output.push_str(&format!("Size: {}\n\n", queue.len()));

    output.push_str("Use cases: Task scheduling, BFS, message queues\n");
    output.push_str("Time Complexity: O(1) for enqueue and dequeue");

    output
}

// ============================================================================
// VALID PARENTHESES
// ============================================================================
// PROBLEM: Check if brackets are properly balanced
// Example: "{[()]}" is valid, "([)]" is not
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Use a stack to track opening brackets
// 2. For each opening bracket, push it
// 3. For each closing bracket, check if it matches the top of stack
// 4. At the end, stack should be empty

fn run_valid_parentheses() -> String {
    let mut output = String::from("Valid Parentheses Checker:\n\n");

    let test_cases = vec![
        "()",
        "()[]{}",
        "(]",
        "([)]",
        "{[()]}",
        "((()))",
        "((())",
    ];

    for test in test_cases {
        let is_valid = is_valid_parentheses(test);
        output.push_str(&format!(
            "\"{}\"\n  → {}\n\n",
            test,
            if is_valid { "✓ Valid" } else { "✗ Invalid" }
        ));
    }

    output.push_str("Approach: Stack to match opening/closing brackets\n");
    output.push_str("Time Complexity: O(n)\nSpace Complexity: O(n)");

    output
}

/// Checks if brackets are balanced
///
/// STEP-BY-STEP:
/// 1. Create an empty stack
/// 2. For each character:
///    - If opening bracket: push to stack
///    - If closing bracket: check if it matches top of stack
/// 3. Stack should be empty at the end
fn is_valid_parentheses(s: &str) -> bool {
    let mut stack = Vec::new();

    for ch in s.chars() {
        match ch {
            // Opening brackets - push to stack
            '(' | '[' | '{' => stack.push(ch),

            // Closing brackets - check if they match
            ')' => {
                if stack.pop() != Some('(') {
                    return false;
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    return false;
                }
            }
            '}' => {
                if stack.pop() != Some('{') {
                    return false;
                }
            }

            _ => {} // Ignore other characters
        }
    }

    // Stack should be empty if all brackets matched
    stack.is_empty()
}
