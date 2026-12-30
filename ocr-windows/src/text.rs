//! Turns recognized words into text, and tells which language read them best.

use windows::Win32::Globalization::{WideCharToMultiByte, WC_NO_BEST_FIT_CHARS};

pub struct Word {
    pub text: String,
    pub left: f32,
    pub right: f32,
    pub height: f32,
}

pub type Line = Vec<Word>;

fn is_kana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{30FF}')
}

fn is_ideograph(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{3FFFF}')
}

/// Characters as wide as they are high, including their punctuation.
fn is_wide(c: char) -> bool {
    is_kana(c) || is_ideograph(c) || matches!(c, '\u{3000}'..='\u{3040}' | '\u{FF01}'..='\u{FF60}')
}

/// Whether Japanese text could contain this character.
fn in_japanese(c: char) -> bool {
    let mut buf = [0; 2];
    let mut replaced = Default::default();
    let mut out = [0; 4];
    let s = c.encode_utf16(&mut buf);
    let n = unsafe { WideCharToMultiByte(932, WC_NO_BEST_FIT_CHARS, s, Some(&mut out), None, Some(&mut replaced)) };
    n > 0 && !replaced.as_bool()
}

/// The usual height of a character.
pub fn height<'a>(lines: impl Iterator<Item = &'a Line>) -> Option<f32> {
    let mut all: Vec<f32> = lines.map(|l| l.iter().map(|w| w.height).fold(0.0, f32::max)).filter(|h| *h > 0.0).collect();
    all.sort_by(f32::total_cmp);
    all.get(all.len() / 2).copied()
}

/// Index of the best result. Each language reads any text as its own, so look
/// for what only it has: kana in Japanese, simplified characters in Chinese.
pub fn choose(found: &[(String, Vec<Line>)]) -> usize {
    let chars = |l: &'_ Vec<Line>| l.iter().flatten().flat_map(|w| w.text.chars()).collect::<Vec<_>>();
    let proof = |(tag, lines): &(String, Vec<Line>)| {
        let c = chars(lines);
        match tag.get(..2) {
            Some("ja") => c.iter().filter(|c| is_kana(**c)).count(),
            Some("zh") => c.iter().filter(|c| is_ideograph(**c) && !in_japanese(**c)).count(),
            _ => 0,
        }
    };
    if found.is_empty() {
        return 0;
    }
    let best = (0..found.len()).rev().max_by_key(|i| proof(&found[*i])).unwrap_or(0);
    if proof(&found[best]) > 0 {
        return best;
    }
    // Without any Chinese or Japanese, the languages without them do better.
    let count = |f: fn(char) -> bool| found.iter().map(|r| chars(&r.1).into_iter().filter(|c| f(*c)).count()).min();
    if count(is_ideograph) == Some(0) {
        let rank = |tag: &str| match tag.get(..2) {
            Some("zh") => 2, // its punctuation is wide
            Some("ja") | Some("ko") => 1,
            _ => 0,
        };
        return (0..found.len()).min_by_key(|i| rank(&found[*i].0)).unwrap_or(0);
    }
    0
}

pub fn join(lines: &[Line]) -> String {
    let all: Vec<String> = lines.iter().map(|l| line(l)).collect();
    all.join("\n")
}

fn line(words: &Line) -> String {
    let h = words.iter().map(|w| w.height).fold(0.0, f32::max);
    let mut s = String::new();
    let mut last: Option<&Word> = None;
    for w in words {
        if let Some(l) = last {
            let wide = |c: Option<char>| c.is_some_and(is_wide);
            let both = wide(l.text.chars().last()) && wide(w.text.chars().next());
            // Wide characters have some space around them already.
            if w.left - l.right > h * if both { 0.7 } else { 0.16 } {
                s.push(' ');
            }
        }
        s += &w.text;
        last = Some(w);
    }
    narrow(&s)
}

/// Makes wide punctuation normal where it stands among Latin text.
fn narrow(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let latin_only = !c.iter().any(|c| is_kana(*c) || is_ideograph(*c));
    let ascii = |i: Option<usize>| i.and_then(|i| c.get(i)).is_some_and(|c| c.is_ascii_alphanumeric());
    let convert = |(i, x): (usize, &char)| match *x {
        '\u{FF01}'..='\u{FF5E}' if latin_only || ascii(i.checked_sub(1)) && ascii(Some(i + 1)) => {
            char::from_u32(*x as u32 - 0xFEE0).unwrap_or(*x)
        }
        x => x,
    };
    c.iter().enumerate().map(convert).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Words of 10 pixels a character, with the given gap before each.
    fn words(all: &[(&str, f32)]) -> Line {
        let mut x = 0.0;
        let word = |(t, gap): &(&str, f32)| {
            let left = x + gap;
            x = left + 10.0 * t.chars().count() as f32;
            Word { text: t.to_string(), left, right: x, height: 20.0 }
        };
        all.iter().map(word).collect()
    }

    #[test]
    fn joining() {
        let j = |w: &[(&str, f32)]| join(&[words(w)]);
        assert_eq!(j(&[("截", 0.0), ("图", 9.0), ("。", 1.0)]), "截图。");
        assert_eq!(j(&[("前", 0.0), ("営", 18.0)]), "前 営");
        assert_eq!(j(&[("用", 0.0), ("Rust", 6.0), ("写", 1.0)]), "用 Rust写");
        assert_eq!(j(&[("Th", 0.0), ("e", 1.0), ("fox", 6.0)]), "The fox");
        assert_eq!(j(&[("19", 0.0), ("．", 1.0), ("99", 1.0), ("％", 1.0)]), "19.99%");
        assert_eq!(j(&[("第", 0.0), ("：", 1.0), ("设", 1.0)]), "第：设");
        assert_eq!(join(&[words(&[("a", 0.0)]), words(&[("b", 0.0)])]), "a\nb");
        assert_eq!(join(&[]), "");
    }

    #[test]
    fn choosing() {
        let r = |tag: &str, s: &str| (tag.to_string(), vec![words(&[(s, 0.0)])]);
        let pick = |a: &[(String, Vec<Line>)]| a[choose(a)].0.clone();
        assert_eq!(pick(&[r("ja", "截圈工具可以沢別イ"), r("zh-Hans-CN", "截图工具可以识别")]), "zh-Hans-CN");
        assert_eq!(pick(&[r("zh-Hans-CN", "東京の氕"), r("ja", "東京の天気です")]), "ja");
        // Both could be right: the first is what the user prefers.
        assert_eq!(pick(&[r("zh-Hans-CN", "会社"), r("ja", "会社")]), "zh-Hans-CN");
        assert_eq!(pick(&[r("zh-Hans-CN", "abc"), r("ja", "abc"), r("en-US", "abc")]), "en-US");
        assert_eq!(choose(&[]), 0);
        assert!(in_japanese('東') && !in_japanese('图') && !in_japanese('识'));
    }
}
