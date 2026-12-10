use std::time::Duration;

use cadence_host::{CoreEvent, EventBus, ModuleGate, Phase, PomodoroEvent};

#[test]
fn the_wire_format_is_tagged() {
    let event = CoreEvent::Pomodoro(PomodoroEvent::PhaseChanged {
        from: Phase::Focus,
        to: Phase::ShortBreak,
        at: 5,
    });
    let json = serde_json::to_string(&event).unwrap();
    assert_eq!(
        json,
        r#"{"topic":"pomodoro","kind":"phase_changed","from":"focus","to":"short_break","at":5}"#
    );
    assert_eq!(serde_json::from_str::<CoreEvent>(&json).unwrap(), event);
}

#[tokio::test]
async fn subscribers_receive_what_the_core_publishes() {
    let gate = ModuleGate::default();
    let bus = EventBus::new(gate.clone());
    gate.set("alpha", true).unwrap();
    let mut events = bus.subscriber().subscribe("alpha");
    let event = CoreEvent::Pomodoro(PomodoroEvent::Started {
        phase: Phase::Focus,
        at: 1,
    });
    bus.publish(event.clone());
    assert_eq!(events.next().await, Some(event));
}

#[tokio::test]
async fn a_disabled_module_does_not_receive_events() {
    let gate = ModuleGate::default();
    let bus = EventBus::new(gate.clone());
    let mut events = bus.subscriber().subscribe("alpha");
    bus.publish(CoreEvent::Pomodoro(PomodoroEvent::Started {
        phase: Phase::Focus,
        at: 1,
    }));
    gate.set("alpha", true).unwrap();
    let wanted = CoreEvent::Pomodoro(PomodoroEvent::Finished {
        phase: Phase::Focus,
        at: 2,
    });
    bus.publish(wanted.clone());
    assert_eq!(events.next().await, Some(wanted));
    gate.set("alpha", false).unwrap();
    bus.publish(CoreEvent::Pomodoro(PomodoroEvent::Started {
        phase: Phase::LongBreak,
        at: 3,
    }));
    let pending = tokio::time::timeout(Duration::from_millis(50), events.next()).await;
    assert!(pending.is_err());
}

#[tokio::test]
async fn the_stream_ends_when_the_bus_is_gone() {
    let gate = ModuleGate::default();
    let bus = EventBus::new(gate.clone());
    gate.set("alpha", true).unwrap();
    let mut events = bus.subscriber().subscribe("alpha");
    drop(bus);
    assert_eq!(events.next().await, None);
}
