// Ніч 6: стани ворожих вузлів (ЛР6, рівні 2-3)

#[derive(Debug, Clone, PartialEq)]
pub enum NodeState {
    Idle,
    Alert(u8),
    Locked(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Calibration {
    pub offset: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SensorReading {
    pub value: f64,
    pub ts: u64,
    pub calibration: Option<Calibration>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GuardNode {
    pub id: String,
    pub state: NodeState,
    pub sensor: Option<SensorReading>,
}

pub fn describe(node: &GuardNode) -> String {
    match &node.state {
        NodeState::Idle => format!("Вузол {} неактивний.", node.id),
        NodeState::Alert(level) => format!("Вузол {} у тривозі, рівень {}.", node.id, level),
        NodeState::Locked(code) => format!("Вузол {} заблокований, код {}.", node.id, code),
    }
}

impl GuardNode {
    /// Idle -> Alert(10); Alert(l) -> Alert(l + 20, але не більше 100); Locked не змінюється.
    pub fn escalate(&mut self) {
        let next = match &self.state {
            NodeState::Idle => NodeState::Alert(10),
            NodeState::Alert(level) => NodeState::Alert(level.saturating_add(20).min(100)),
            NodeState::Locked(code) => NodeState::Locked(code.clone()),
        };
        self.state = next;
    }

    pub fn lock(&mut self, code: String) {
        self.state = NodeState::Locked(code);
    }
}

pub const CRITICAL_LEVEL: f64 = 90.0;

fn calibration_part(cal: &Option<Calibration>) -> String {
    match cal {
        None => String::new(),
        Some(c) => {
            if c.offset.is_finite() {
                format!(", калібр {:+.1}", c.offset)
            } else {
                String::from(", калібр некоректний")
            }
        }
    }
}

pub fn sensor_summary(node: &GuardNode) -> String {
    match &node.sensor {
        None => String::from("Сенсор не підключений"),
        Some(reading) => {
            let cal = calibration_part(&reading.calibration);
            if !reading.value.is_finite() {
                // NaN або нескінченність - показник використовувати не можна
                format!("Некоректний показник о {}{}", reading.ts, cal)
            } else if reading.value > CRITICAL_LEVEL {
                format!("КРИТИЧНО: {:.1} о {}{}", reading.value, reading.ts, cal)
            } else {
                format!("Показник {:.1} о {}{}", reading.value, reading.ts, cal)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, state: NodeState) -> GuardNode {
        GuardNode { id: String::from(id), state, sensor: None }
    }

    #[test]
    fn describe_reports_state() {
        let idle = GuardNode { id: String::from("PX-01"), state: NodeState::Idle, sensor: None };
        let alert = GuardNode { id: String::from("PX-02"), state: NodeState::Alert(42), sensor: None };
        let locked = GuardNode {
            id: String::from("PX-03"),
            state: NodeState::Locked(String::from("L-9")),
            sensor: None,
        };
        assert_eq!(describe(&idle), "Вузол PX-01 неактивний.");
        assert_eq!(describe(&alert), "Вузол PX-02 у тривозі, рівень 42.");
        assert_eq!(describe(&locked), "Вузол PX-03 заблокований, код L-9.");
    }

    #[test]
    fn escalate_moves_through_states() {
        let mut n = node("PX-10", NodeState::Idle);
        n.escalate();
        assert_eq!(n.state, NodeState::Alert(10));
        n.escalate();
        assert_eq!(n.state, NodeState::Alert(30));
    }

    #[test]
    fn escalate_is_capped_at_100() {
        let mut n = node("PX-11", NodeState::Alert(95));
        n.escalate();
        assert_eq!(n.state, NodeState::Alert(100));
        let mut m = node("PX-12", NodeState::Alert(250));
        m.escalate();
        assert_eq!(m.state, NodeState::Alert(100));
    }

    #[test]
    fn locked_stays_locked() {
        let mut n = node("PX-13", NodeState::Alert(55));
        n.lock(String::from("K-23"));
        n.escalate();
        assert_eq!(n.state, NodeState::Locked(String::from("K-23")));
    }

    #[test]
    fn sensor_summary_cases() {
        let mut n = node("PX-20", NodeState::Idle);
        assert_eq!(sensor_summary(&n), "Сенсор не підключений");

        n.sensor = Some(SensorReading { value: 42.25, ts: 1700, calibration: None });
        assert_eq!(sensor_summary(&n), "Показник 42.2 о 1700");

        n.sensor = Some(SensorReading {
            value: 93.46,
            ts: 1800,
            calibration: Some(Calibration { offset: 1.5 }),
        });
        assert_eq!(sensor_summary(&n), "КРИТИЧНО: 93.5 о 1800, калібр +1.5");

        n.sensor = Some(SensorReading {
            value: 90.0,
            ts: 1900,
            calibration: Some(Calibration { offset: -0.3 }),
        });
        assert_eq!(sensor_summary(&n), "Показник 90.0 о 1900, калібр -0.3");

        n.sensor = Some(SensorReading { value: f64::NAN, ts: 2000, calibration: None });
        assert_eq!(sensor_summary(&n), "Некоректний показник о 2000");
    }
}
