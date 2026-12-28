//! Mensajes MIDI y elección de puerto.

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Event {
    On { pitch: u8, vel: u8 },
    Off { pitch: u8 },
    Sustain(bool),
}

/// Los pads del MiniLab 3 usan el canal 10; no son teclas y se ignoran.
pub fn parse_message(msg: &[u8]) -> Option<Event> {
    let [status, a, b] = *msg else { return None };
    if status & 0x0F == 9 {
        return None;
    }
    match status & 0xF0 {
        0x90 if b > 0 => Some(Event::On { pitch: a, vel: b }),
        0x80 | 0x90 => Some(Event::Off { pitch: a }),
        0xB0 if a == 64 => Some(Event::Sustain(b >= 64)),
        _ => None,
    }
}

/// El MiniLab 3 publica varios puertos; las teclas llegan por "Minilab3 MIDI".
pub fn choose_port(names: &[String], wanted: Option<&str>) -> Option<usize> {
    if let Some(i) = wanted.and_then(|w| names.iter().position(|n| n == w)) {
        return Some(i);
    }
    let lower: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
    let usable = |n: &str| !["thru", "mcu", "hui", "alv", "din", "through"].iter().any(|bad| n.contains(bad));
    lower
        .iter()
        .position(|n| n.contains("minilab") && n.ends_with("midi"))
        .or_else(|| lower.iter().position(|n| usable(n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_keys_pedal_and_ignores_pads() {
        assert_eq!(parse_message(&[0x90, 60, 100]), Some(Event::On { pitch: 60, vel: 100 }));
        assert_eq!(parse_message(&[0x90, 60, 0]), Some(Event::Off { pitch: 60 }));
        assert_eq!(parse_message(&[0x80, 60, 40]), Some(Event::Off { pitch: 60 }));
        assert_eq!(parse_message(&[0xB0, 64, 127]), Some(Event::Sustain(true)));
        assert_eq!(parse_message(&[0x99, 36, 100]), None);
        assert_eq!(parse_message(&[0xF8]), None);
    }

    #[test]
    fn prefers_the_minilab_keys_port() {
        let names: Vec<String> = ["Minilab3 DIN THRU", "Minilab3 MCU/HUI", "Minilab3 ALV", "Minilab3 MIDI"]
            .map(String::from)
            .to_vec();
        assert_eq!(choose_port(&names, None), Some(3));
        assert_eq!(choose_port(&names, Some("Minilab3 ALV")), Some(2));
        assert_eq!(choose_port(&names[..3], None), None);
        assert_eq!(choose_port(&["Otro teclado".into()], Some("desconectado")), Some(0));
    }
}
