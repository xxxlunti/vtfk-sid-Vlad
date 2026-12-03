// Ніч 5: читання чужих логів (ЛР5, рівні 2-3)

pub fn decode_fragment(log: String) -> String {
    let decoded = process(&log);
    format!("{} / оригінал: {}", decoded, log)
}

fn process(s: &str) -> String {
    s.to_uppercase()
}

/// Повертає довшу з двох координат. Якщо довжини рівні - першу.
/// 'a показує, що результат живе не довше за обидва аргументи.
pub fn pick_longer_coordinate<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

/// Стара версія (до рефакторингу): зайві клонування на кожному кроці.
pub fn decode_all_old(fragments: Vec<String>) -> Vec<String> {
    let mut result = Vec::new();
    for f in fragments.clone() {
        let copy = f.clone();
        result.push(copy.to_uppercase().clone());
    }
    result
}

/// Нова версія: працює через позичання, без жодного .clone().
pub fn decode_all(fragments: &[String]) -> Vec<String> {
    fragments.iter().map(|f| f.to_uppercase()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_fragment_smoke() {
        assert_eq!(
            decode_fragment(String::from("sector-b7-level-minus3")),
            "SECTOR-B7-LEVEL-MINUS3 / оригінал: sector-b7-level-minus3"
        );
    }

    #[test]
    fn longer_coordinate_is_chosen() {
        assert_eq!(pick_longer_coordinate("b7", "sector-b7"), "sector-b7");
        assert_eq!(pick_longer_coordinate("sector-a4-hotel", "a4"), "sector-a4-hotel");
        assert_eq!(pick_longer_coordinate("ab", "cd"), "ab");
    }

    #[test]
    fn decode_all_same_as_old() {
        let data = vec![
            String::from("sector-a1-echo"),
            String::from("sector-a4-hotel"),
            String::new(),
        ];
        assert_eq!(decode_all(&data), decode_all_old(data.clone()));
    }
}
