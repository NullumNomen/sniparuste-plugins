//! Text recognition plugin for Sniparuste, using the engine built into Windows.
//! Reads a PNG from standard input and writes the text to standard output.
//!
//! The engine knows one language at a time, reads small text badly and puts
//! spaces between all Chinese and Japanese characters. So this program tries
//! the installed languages, enlarges small text and joins the words itself.

mod text;

use std::io::{Read, Write};
use text::{Line, Word};
use windows::core::{Error, Result, HSTRING};
use windows::Foundation::IAsyncOperation;
use windows::Globalization::Language;
use windows::Graphics::Imaging::*;
use windows::Media::Ocr::{OcrEngine, OcrResult};
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};

/// Character height in pixels the engine reads best.
const IDEAL: f32 = 32.0;
/// Pixels the enlarged picture may have.
const MAX_PIXELS: f64 = 32e6;
/// Each one costs time.
const MAX_LANGUAGES: usize = 4;

fn open(png: &[u8]) -> Result<BitmapDecoder> {
    let stream = InMemoryRandomAccessStream::new()?;
    let w = DataWriter::CreateDataWriter(&stream)?;
    w.WriteBytes(png)?;
    w.StoreAsync()?.get()?;
    w.DetachStream()?;
    stream.Seek(0)?;
    BitmapDecoder::CreateAsync(&stream)?.get()
}

fn scaled(d: &BitmapDecoder, factor: f64) -> Result<SoftwareBitmap> {
    let size = |n: u32| ((n as f64 * factor).round() as u32).max(1);
    let t = BitmapTransform::new()?;
    t.SetScaledWidth(size(d.PixelWidth()?))?;
    t.SetScaledHeight(size(d.PixelHeight()?))?;
    t.SetInterpolationMode(BitmapInterpolationMode::Cubic)?;
    d.GetSoftwareBitmapTransformedAsync(
        BitmapPixelFormat::Bgra8,
        BitmapAlphaMode::Premultiplied,
        &t,
        ExifOrientationMode::IgnoreExifOrientation,
        ColorManagementMode::DoNotColorManage,
    )?
    .get()
}

/// The engines to try, in the order of the user's languages.
fn engines(only: Option<&str>) -> Result<Vec<(String, OcrEngine)>> {
    if let Some(tag) = only {
        let e = OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&HSTRING::from(tag))?)?;
        return Ok(vec![(tag.to_string(), e)]);
    }
    let mut all = Vec::new();
    // Fails when none of the user's languages can be recognized.
    if let Ok(e) = OcrEngine::TryCreateFromUserProfileLanguages() {
        all.push((e.RecognizerLanguage()?.LanguageTag()?.to_string(), e));
    }
    for l in OcrEngine::AvailableRecognizerLanguages()? {
        let tag = l.LanguageTag()?.to_string();
        if all.len() < MAX_LANGUAGES && all.iter().all(|a| a.0 != tag) {
            all.push((tag, OcrEngine::TryCreateFromLanguage(&l)?));
        }
    }
    Ok(all)
}

fn lines(r: &OcrResult) -> Result<Vec<Line>> {
    let mut all = Vec::new();
    for l in r.Lines()? {
        let mut words = Vec::new();
        for w in l.Words()? {
            let b = w.BoundingRect()?;
            words.push(Word { text: w.Text()?.to_string(), left: b.X, right: b.X + b.Width, height: b.Height });
        }
        all.push(words);
    }
    Ok(all)
}

/// Lets all engines read the picture at the same time.
fn read(engines: &[(String, OcrEngine)], b: &SoftwareBitmap) -> Result<Vec<(String, Vec<Line>)>> {
    let jobs: Vec<IAsyncOperation<OcrResult>> = engines.iter().map(|e| e.1.RecognizeAsync(b)).collect::<Result<_>>()?;
    engines.iter().zip(jobs).map(|(e, j)| Ok((e.0.clone(), lines(&j.get()?)?))).collect()
}

fn recognize(png: &[u8], only: Option<&str>) -> Result<Option<String>> {
    let engines = engines(only)?;
    if engines.is_empty() {
        return Ok(None);
    }
    let d = open(png)?;
    let (w, h) = (d.PixelWidth()? as f64, d.PixelHeight()? as f64);
    let largest = (OcrEngine::MaxImageDimension()? as f64 / w.max(h)).min((MAX_PIXELS / (w * h)).sqrt());
    let first = largest.min(1.0);
    let mut found = read(&engines, &scaled(&d, first)?)?;
    let height = text::height(found.iter().flat_map(|f| &f.1));
    // Nothing found may also mean that the text was too small.
    let factor = height.map_or(2.0, |h| (IDEAL / h) as f64).min(4.0) * first;
    if factor.min(largest) > first * 1.15 {
        let again = read(&engines, &scaled(&d, factor.min(largest))?)?;
        if again.iter().any(|f| !f.1.is_empty()) {
            found = again;
        }
    }
    let best = text::choose(&found);
    Ok(Some(text::join(&found[best].1)))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let only = match &args[..] {
        [flag, tag] if flag == "--lang" => Some(tag.as_str()),
        _ => None,
    };
    let mut png = Vec::new();
    let result = std::io::stdin().read_to_end(&mut png).map_err(Error::from).and_then(|_| recognize(&png, only));
    let (out, code) = match result {
        Ok(Some(s)) => (s, 0),
        Ok(None) => (
            "Windows 没有安装文字识别语言，请在“设置 > 时间和语言 > 语言”里添加。\n\
             No recognition language is installed. Add one under Settings > Time & language."
                .into(),
            1,
        ),
        Err(e) => (e.message(), 1),
    };
    let _ = std::io::stdout().write_all(out.as_bytes());
    std::process::exit(code);
}
