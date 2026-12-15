use sha2::{Digest, Sha256};

use sidkit::guard::{describe, sensor_summary, Calibration, GuardNode, NodeState, SensorReading};
use sidkit::intel::process_all;
use sidkit::logscan::{decode_fragment, pick_longer_coordinate};

trait DataSource {
    fn fetch(&self) -> String;
}

struct CorporateServer {
    seed: String,
}

impl DataSource for CorporateServer {
    fn fetch(&self) -> String {
        self.seed.clone()
    }
}

fn generate_key(seed: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(seed.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn forge_key_from_source(source: &dyn DataSource) -> Result<String, &'static str> {
    let seed = source.fetch();
    if seed.trim().is_empty() {
        return Err("Empty seed");
    }
    Ok(generate_key(&seed))
}

fn night5_demo() {
    // варіант: N = 23, 23 % 4 = 3
    println!("{}", decode_fragment(String::from("sector-a4-hotel")));
    println!("Довша координата: {}", pick_longer_coordinate("sector-a4", "sector-a4-hotel"));
}

fn night6_demo() {
    // варіант: N = 23, 23 % 4 = 3 -> старт з Alert(55)
    let mut node = GuardNode {
        id: String::from("PX-23"),
        state: NodeState::Alert(55),
        sensor: Some(SensorReading {
            value: 91.37,
            ts: 1733230800,
            calibration: Some(Calibration { offset: -0.4 }),
        }),
    };
    node.escalate();
    println!("{}", describe(&node));
    println!("{}", sensor_summary(&node));
}

fn night7_demo() {
    let _ = std::fs::write("fixtures/corrupted_log.bin", b"ok-line\n\xff\xfe\x00bad");
    let paths = [
        "fixtures/clean_log.txt",
        "fixtures/missing_log.txt",
        "fixtures/corrupted_log.bin",
    ];
    let ok = process_all(&paths, "incidents.log");
    println!("Ніч 7: прочитано {ok} з {} логів, решта у incidents.log", paths.len());
}

fn main() {
    let server = CorporateServer { seed: String::from("vtfk-sid-perimeter-b7") };
    match forge_key_from_source(&server) {
        Ok(key) => println!("Generated SHA-256 key: {}", key),
        Err(err) => eprintln!("{}", err),
    }

    night5_demo();
    night6_demo();
    night7_demo();
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockDataSource {
        canned_response: String,
    }

    impl DataSource for MockDataSource {
        fn fetch(&self) -> String {
            self.canned_response.clone()
        }
    }

    #[test]
    fn generate_key_is_deterministic() {
        assert_eq!(generate_key("alpha"), generate_key("alpha"));
    }

    #[test]
    fn generate_key_differs_for_different_seed() {
        assert_ne!(generate_key("alpha"), generate_key("beta"));
    }

    #[test]
    fn mock_source_success_scenario() {
        let mock = MockDataSource { canned_response: String::from("corp-server-token-42") };
        assert_eq!(forge_key_from_source(&mock), Ok(generate_key("corp-server-token-42")));
    }

    #[test]
    fn mock_source_empty_error_scenario() {
        let mock = MockDataSource { canned_response: String::new() };
        assert!(forge_key_from_source(&mock).is_err());
    }
}
