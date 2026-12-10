use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::gate::ModuleGate;

const CAPACITY: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PomodoroEvent {
    Started { phase: Phase, at: i64 },
    PhaseChanged { from: Phase, to: Phase, at: i64 },
    Finished { phase: Phase, at: i64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockEvent {
    Started { name: String, at: i64 },
    Paused { name: String, at: i64 },
    Resumed { name: String, at: i64 },
    Ended { name: String, at: i64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "topic", rename_all = "snake_case")]
pub enum CoreEvent {
    Pomodoro(PomodoroEvent),
    Block(BlockEvent),
}

#[derive(Debug, Clone)]
struct Envelope {
    event: CoreEvent,
    enabled: Arc<[String]>,
}

#[derive(Debug)]
pub struct EventBus {
    sender: broadcast::Sender<Envelope>,
    gate: ModuleGate,
}

impl EventBus {
    #[must_use]
    pub fn new(gate: ModuleGate) -> Self {
        Self {
            sender: broadcast::Sender::new(CAPACITY),
            gate,
        }
    }

    pub fn publish(&self, event: CoreEvent) {
        let enabled = self.gate.snapshot().unwrap_or_default().into();
        let _ = self.sender.send(Envelope { event, enabled });
    }

    #[must_use]
    pub fn subscriber(&self) -> EventSubscriber {
        EventSubscriber {
            sender: self.sender.downgrade(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct EventSubscriber {
    sender: broadcast::WeakSender<Envelope>,
}

impl EventSubscriber {
    #[must_use]
    pub fn subscribe(&self, id: &str) -> ModuleEvents {
        ModuleEvents {
            receiver: self.sender.upgrade().map(|sender| sender.subscribe()),
            id: id.to_owned(),
        }
    }
}

#[derive(Debug)]
pub struct ModuleEvents {
    receiver: Option<broadcast::Receiver<Envelope>>,
    id: String,
}

impl ModuleEvents {
    pub async fn next(&mut self) -> Option<CoreEvent> {
        let receiver = self.receiver.as_mut()?;
        loop {
            match receiver.recv().await {
                Ok(envelope) if envelope.enabled.contains(&self.id) => {
                    return Some(envelope.event);
                }
                Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    }
}
