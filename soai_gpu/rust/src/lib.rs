// Nauka i pisanie modelem języka z biblioteki soai na karcie graficznej. Funkcje pub mają te same nazwy co w src/soai_gpu.sowa.
// Liczby przychodzą i wracają jako pliki .npy, bo biblioteka w Ruście nie przyjmuje list.
//
// - lib.rs: sprawdzenie danych.
// - model.rs: kolejność działań: model od wejścia do wyniku, z powrotem do poprawek wag i sama zmiana wag.
// - metal.rs: rozmowa z kartą.
// - kernels.metal: same wzory, czyli kod, który działa na karcie.
// - numbers.rs: pliki .npy i losowanie.
#[cfg(target_os = "macos")]
mod metal;
#[cfg(target_os = "macos")]
mod model;
mod numbers;

use numbers::{read_npy, write_npy};

#[derive(Clone, Copy)]
pub(crate) struct Size {
    tokens: usize,
    window: usize,
    width: usize,
    heads: usize,
    layers: usize,
}

pub(crate) struct Plan {
    done: usize,
    steps: usize,
    batch: usize,
    rate: f64,
    dropout: f64,
    seed: i64,
}

// Wagi modelu i to, co Adam pamięta o poprzednich poprawkach.
pub(crate) struct State {
    weights: Vec<f32>,
    speed: Vec<f32>,
    spread: Vec<f32>,
}

// Największa liczba liczb w jednej tablicy na karcie. Numery liczb mają tam 32 bity.
const MOST: usize = 1 << 30;

impl Size {
    fn new(tokens: i64, window: i64, width: i64, heads: i64, layers: i64) -> Result<Size, &'static str> {
        let all = [tokens, window, width, heads, layers];
        if all.iter().any(|&x| x < 1) || width % heads != 0 {
            return Err("BadData");
        }
        // Każda z tych liczb z osobna ma być na tyle mała, żeby iloczyny niżej mieściły się w usize.
        if all.iter().any(|&x| x > 1 << 20) || layers > 1 << 10 {
            return Err("TooBig");
        }
        let size = Size { tokens: tokens as usize, window: window as usize, width: width as usize, heads: heads as usize, layers: layers as usize };
        if size.weights() > MOST { Err("TooBig") } else { Ok(size) }
    }

    fn layer(&self) -> usize {
        12 * self.width * self.width + 10 * self.width
    }

    // Gdzie w wagach kończą się warstwy, a zaczyna ostatnia normalizacja.
    fn end(&self) -> usize {
        (self.tokens + self.window) * self.width + self.layers * self.layer()
    }

    fn weights(&self) -> usize {
        self.end() + 2 * self.width + self.tokens * self.width + self.tokens
    }

    // Czy tablice dla tylu kawałków tekstu zmieszczą się na karcie.
    fn fits(&self, pieces: usize) -> bool {
        let rows = pieces.saturating_mul(self.window);
        [4 * self.width, self.tokens, self.heads * self.window].iter().all(|&x| rows.saturating_mul(x) <= MOST)
    }
}

pub fn train_text(training: &[u8], text: &[u8], tokens: i64, window: i64, width: i64, heads: i64, layers: i64, done: i64, steps: i64, batch: i64, rate: f64, dropout: f64, seed: i64) -> Result<Vec<u8>, &'static str> {
    let size = Size::new(tokens, window, width, heads, layers)?;
    let text = read_text(text, size)?;
    let (rows, values) = read_npy(training).ok_or("BadData")?;
    let count = size.weights();
    if rows != 3 || values.len() != 3 * count || text.len() <= size.window {
        return Err("BadData");
    }
    if done < 0 || steps < 1 || batch < 1 || seed < 0 || !(rate > 0.0) || !(0.0..1.0).contains(&dropout) {
        return Err("BadData");
    }
    if steps.saturating_mul(batch).saturating_mul(window) > MOST as i64 || !size.fits(batch as usize) {
        return Err("TooBig");
    }
    if !finite(&values) {
        return Err("Overflow");
    }
    let plan = Plan { done: done as usize, steps: steps as usize, batch: batch as usize, rate, dropout, seed };
    let mut parts = values.chunks(count).map(|x| x.to_vec());
    let state = State { weights: parts.next().unwrap(), speed: parts.next().unwrap(), spread: parts.next().unwrap() };
    let after = on_card(|| train(&state, size, &text, &plan))?;
    if ![&after.weights, &after.speed, &after.spread].into_iter().all(|x| finite(x)) {
        return Err("Overflow");
    }
    Ok(write_npy(&[&after.weights, &after.speed, &after.spread]))
}

pub fn text_error(weights: &[u8], text: &[u8], tokens: i64, window: i64, width: i64, heads: i64, layers: i64) -> Result<f64, &'static str> {
    let size = Size::new(tokens, window, width, heads, layers)?;
    let text = read_text(text, size)?;
    let (_, weights) = read_npy(weights).ok_or("BadData")?;
    if weights.len() != size.weights() || text.len() < 2 {
        return Err("BadData");
    }
    if !finite(&weights) {
        return Err("Overflow");
    }
    if !size.fits(ERROR_PIECES) {
        return Err("TooBig");
    }
    on_card(|| error(&weights, size, &text)).and_then(|x| if x.is_finite() { Ok(x) } else { Err("Overflow") })
}

pub fn write_text(weights: &[u8], start: &[u8], tokens: i64, window: i64, width: i64, heads: i64, layers: i64, count: i64, temperature: f64, seed: i64) -> Result<Vec<u8>, &'static str> {
    let size = Size::new(tokens, window, width, heads, layers)?;
    let start = read_text(start, size)?;
    let (_, weights) = read_npy(weights).ok_or("BadData")?;
    if weights.len() != size.weights() || start.is_empty() || count < 0 || seed < 0 || !(temperature >= 0.0 && temperature.is_finite()) {
        return Err("BadData");
    }
    if count > MOST as i64 {
        return Err("TooBig");
    }
    if !finite(&weights) {
        return Err("Overflow");
    }
    let added = on_card(|| write(&weights, size, &start, count as usize, temperature, seed))?;
    Ok(write_npy(&[&added.iter().map(|&x| x as f32).collect::<Vec<_>>()]))
}

// Liczba za duża na 32 bity zamienia się w nieskończoność.
fn finite(values: &[f32]) -> bool {
    values.iter().all(|x| x.is_finite())
}

// Ile kawałków tekstu naraz liczy text_error.
pub(crate) const ERROR_PIECES: usize = 32;

fn read_text(file: &[u8], size: Size) -> Result<Vec<u32>, &'static str> {
    let (_, values) = read_npy(file).ok_or("BadData")?;
    if values.iter().all(|&x| x >= 0.0 && x < size.tokens as f32 && x.fract() == 0.0) {
        Ok(values.iter().map(|&x| x as u32).collect())
    } else {
        Err("BadData")
    }
}

#[cfg(target_os = "macos")]
use model::{error, on_card, train, write};

#[cfg(not(target_os = "macos"))]
fn on_card<T>(_: impl FnOnce() -> Result<T, &'static str>) -> Result<T, &'static str> {
    Err("NoGpu")
}
#[cfg(not(target_os = "macos"))]
fn train(_: &State, _: Size, _: &[u32], _: &Plan) -> Result<State, &'static str> {
    Err("NoGpu")
}
#[cfg(not(target_os = "macos"))]
fn error(_: &[f32], _: Size, _: &[u32]) -> Result<f64, &'static str> {
    Err("NoGpu")
}
#[cfg(not(target_os = "macos"))]
fn write(_: &[f32], _: Size, _: &[u32], _: usize, _: f64, _: i64) -> Result<Vec<u32>, &'static str> {
    Err("NoGpu")
}
