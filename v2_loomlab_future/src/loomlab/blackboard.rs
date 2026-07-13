use std::sync::{Arc, RwLock};

use crate::loomlab::domain::ConflictClause;

/// Represents an event emitted by the OptimizationDomain that Loom scripts can subscribe to.
#[derive(Debug, Clone)]
pub enum OptimizationEvent<E> {
    /// A structural conflict was detected during constraint propagation.
    ConflictDetected(ConflictClause<E>),
    /// A specific element's state was perturbed (e.g., via Intervener fork experiments).
    StatePerturbed(E),
    /// A globally valid solution was found.
    SolutionFound,
}

/// A trait for systems (like the Loom VM bindings) to listen to optimization events.
pub trait EventListener<E>: Send + Sync {
    fn on_event(&self, event: &OptimizationEvent<E>);
}

/// The central IPC event router between the Rust Micro-Kernel and the Loom script engine.
pub struct Blackboard<E> {
    subscribers: Vec<Box<dyn EventListener<E>>>,
}

impl<E: Clone + Send + Sync> Blackboard<E> {
    pub fn new() -> Self {
        Self {
            subscribers: Vec::new(),
        }
    }

    /// Subscribes a new listener to the event bus.
    pub fn subscribe(&mut self, listener: Box<dyn EventListener<E>>) {
        self.subscribers.push(listener);
    }

    /// Publishes an event synchronously to all registered listeners.
    /// This acts as the direct FFI transition point into the Loom script VM.
    pub fn publish(&self, event: OptimizationEvent<E>) {
        for subscriber in &self.subscribers {
            subscriber.on_event(&event);
        }
    }
}
