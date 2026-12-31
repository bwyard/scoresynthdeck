use crate::sound_file::{self, ENDINGS};

/// Letters of a name. More do not fit on the screen.
pub const LONGEST_NAME: usize = 40;

const DIGITS: usize = 14;

/// A number worked out from everything in a file, so that the same file has the same one wherever it is. It is below
/// 2^53, because the window knows no whole numbers above that. It must never change, or songs lose their samples.
pub fn number(file: &[u8]) -> u64 {
    const PRIME: u64 = 0x9e37_79b9_7f4a_7c15;
    let mix = |sum: u64, word: u64| {
        let sum = (sum ^ word).wrapping_mul(PRIME);
        sum ^ (sum >> 32)
    };
    let (words, rest) = file.as_chunks::<8>();
    let sum = words
        .iter()
        .map(|word| u64::from_le_bytes(*word))
        .chain(rest.iter().map(|byte| u64::from(*byte)))
        .fold(file.len() as u64, mix);
    mix(sum, PRIME) >> 11
}

/// A name that fits on the screen and in the name of a file.
pub fn clean(name: &str) -> String {
    let is_fine = |letter: char| letter.is_alphanumeric() || " -_+#&'!,()".contains(letter);
    let fine: String = name
        .chars()
        .map(|letter| if is_fine(letter) { letter } else { ' ' })
        .collect();
    let words: Vec<&str> = fine.split_whitespace().collect();
    let name: String = words.join(" ").chars().take(LONGEST_NAME).collect();
    name.trim_end().to_owned()
}

pub(super) fn named(name: &str) -> String {
    let name = clean(name);
    if name.is_empty() {
        "Sample".into()
    } else {
        name
    }
}

pub(super) fn file_name(name: &str, id: u64, file: &[u8]) -> String {
    let ending = sound_file::ending(file);
    format!("{} {id:0DIGITS$x}.{ending}", named(name))
}

/// A name without its ending, if that is one of a sound file.
pub(super) fn stem(file: &str) -> Option<&str> {
    let (stem, ending) = file.rsplit_once('.')?;
    let is_sound = ENDINGS
        .iter()
        .any(|known| ending.eq_ignore_ascii_case(known));
    is_sound.then_some(stem)
}

/// The name and the number of a file in the folder, if it has both.
pub(super) fn parts_of(file: &str) -> Option<(&str, u64)> {
    let (name, digits) = stem(file)?.rsplit_once(' ')?;
    let is_number = digits.len() == DIGITS;
    let id = u64::from_str_radix(is_number.then_some(digits)?, 16).ok()?;
    Some((name, id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pretend::tone;

    /// The numbers are in the songs that people have.
    #[test]
    fn the_number_of_a_file_never_changes() {
        assert_eq!(number(b""), 0x001b_e885_a442_218e);
        assert_eq!(number(b"a sample, and more"), 0x000f_c785_8d73_ab3a);
        assert!(number(&[0xff; 99]) < 1 << 53);
    }

    #[test]
    fn files_that_differ_have_other_numbers() {
        let file = tone(400, 0.05);
        let mut known = std::collections::BTreeSet::from([number(&file), number(&file[1..])]);
        for at in 0..file.len() {
            let mut other = file.clone();
            other[at] ^= 1;
            assert!(known.insert(number(&other)), "{at}");
        }
    }

    #[test]
    fn a_name_fits_on_the_screen_and_on_every_disk() {
        for (name, wanted) in [
            ("Kick", "Kick"),
            ("  Big   Kick\n", "Big Kick"),
            ("../../etc/passwd", "etc passwd"),
            ("C:\\Kick?*.x", "C Kick x"),
            ("Bäss 2", "Bäss 2"),
            ("***", ""),
        ] {
            assert_eq!(clean(name), wanted);
        }
        assert_eq!(clean(&"long ".repeat(20)).chars().count(), 39);
        assert_eq!(parts_of(&file_name("...", 7, b"")), Some(("Sample", 7)));
    }
}
