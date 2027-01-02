// Model języka na karcie: te same działania i w tej samej kolejności co w impl/text_model.impl.sowa biblioteki soai.
// Liczby dla kilku kawałków tekstu stoją w wierszach: najpierw wszystkie tokeny pierwszego kawałka, potem drugiego.
use crate::metal::{Buffer, Card, Sent, Slot, Work};
use crate::numbers::{drawn, mix, random_numbers, random_places};
use crate::{Plan, Size, State, ERROR_PIECES};
use objc2::rc::autoreleasepool;
use std::collections::VecDeque;
use std::sync::OnceLock;

type Floats = Buffer<f32>;
type Numbers = Buffer<u32>;
type Failed = &'static str;

// Przygotowanie karty trwa, więc program robi to raz.
fn card() -> Result<&'static Card, Failed> {
    static CARD: OnceLock<Option<Card>> = OnceLock::new();
    CARD.get_or_init(Card::new).as_ref().ok_or("NoGpu")
}

// Obiekty Metala znikają z końcem tej funkcji, a nie dopiero z końcem programu.
pub fn on_card<T>(work: impl FnOnce() -> Result<T, Failed>) -> Result<T, Failed> {
    autoreleasepool(|_| work())
}

// Ile kroków nauki czeka na kartę. Gdy jeden się liczy, następny ma być już gotowy.
const WAITING: usize = 4;

pub fn train(state: &State, size: Size, text: &[u32], plan: &Plan) -> Result<State, Failed> {
    let card = card()?;
    let weights = card.filled(&state.weights)?;
    let speed = card.filled(&state.speed)?;
    let spread = card.filled(&state.spread)?;
    let slopes = card.buffer(size.weights())?;
    let memory = Memory::new(card, size, plan.batch, true)?;
    let mut sent = VecDeque::new();
    if plan.dropout == 0.0 {
        sent.push_back(card.send(|work| memory.keep_all(work)));
    }
    let (mut speed_gap, mut spread_gap) = (power(0.9, plan.done), power(0.999, plan.done));
    for step in plan.done..plan.done + plan.steps {
        let seed = mix(plan.seed, step as i64);
        let starts = random_places(plan.batch, text.len() - size.window, mix(seed, 1));
        speed_gap *= 0.9;
        spread_gap *= 0.999;
        let adam = [((plan.rate / (1.0 - speed_gap)) as f32).to_bits(), ((1.0 / (1.0 - spread_gap)) as f32).to_bits()];
        let step: Result<Sent, Failed> = autoreleasepool(|_| {
            let batch = Batch::new(card, text, &starts, size.window)?;
            let (groups, rows) = groups(&batch.tokens, size.tokens);
            let (groups, rows) = (card.filled(&groups)?, card.filled(&rows)?);
            Ok(card.send(|work| {
                let run = Run { work, size, weights: &weights, memory: &memory, pieces: plan.batch, length: size.window };
                if plan.dropout > 0.0 {
                    run.drop_some(plan.dropout, mix(seed, 2));
                }
                run.forward(&batch.text);
                run.back(&batch, &groups, &rows, &slopes);
                work.each("adam", &[(&weights).into(), (&speed).into(), (&spread).into(), (&slopes).into()], &adam, [weights.len(), 1, 1]);
            }))
        });
        sent.push_back(step?);
        if sent.len() > WAITING {
            sent.pop_front().unwrap().wait();
        }
    }
    sent.iter().for_each(Sent::wait);
    Ok(State { weights: weights.read(), speed: speed.read(), spread: spread.read() })
}

// Średni błąd na całym tekście. Całe okna liczą się po kilka naraz, a końcówka krótsza od okna osobno.
pub fn error(weights: &[f32], size: Size, text: &[u32]) -> Result<f64, Failed> {
    let card = card()?;
    let weights = card.filled(weights)?;
    let memory = Memory::new(card, size, ERROR_PIECES, false)?;
    let known = text.len() - 1;
    let errors: Floats = card.buffer(known)?;
    let mut sent = VecDeque::from([card.send(|work| memory.keep_all(work))]);
    let starts: Vec<usize> = (0..known).step_by(size.window).collect();
    let whole = known / size.window;
    let (full, rest) = starts.split_at(whole);
    for starts in full.chunks(ERROR_PIECES).chain(rest.chunks(1)) {
        let length = size.window.min(known - starts[0]);
        let step: Result<Sent, Failed> = autoreleasepool(|_| {
            let batch = Batch::new(card, text, starts, length)?;
            Ok(card.send(|work| {
                let run = Run { work, size, weights: &weights, memory: &memory, pieces: starts.len(), length };
                run.forward(&batch.text);
                let slots = [(&memory.scores).into(), weights.from(size.end() + (2 + size.tokens) * size.width), (&batch.actual).into(), errors.from(starts[0])];
                work.each("token_errors", &slots, &[size.tokens as u32], [starts.len() * length, 1, 1]);
            }))
        });
        sent.push_back(step?);
        if sent.len() > WAITING {
            sent.pop_front().unwrap().wait();
        }
    }
    sent.iter().for_each(Sent::wait);
    Ok(errors.read().iter().map(|&x| x as f64).sum::<f64>() / known as f64)
}

// Dopisuje count tokenów po start, tak jak soai.write_text: każdy nowy token to jeden przebieg modelu przez ostatnie
// window tokenów. Losuje procesor, bo to tylko tokens liczb.
pub fn write(weights: &[f32], size: Size, start: &[u32], count: usize, temperature: f64, seed: i64) -> Result<Vec<u32>, Failed> {
    let card = card()?;
    let on_card = card.filled(weights)?;
    let memory = Memory::new(card, size, 1, false)?;
    card.send(|work| memory.keep_all(work)).wait();
    let bias = &weights[size.end() + (2 + size.tokens) * size.width..];
    let mut text = start.to_vec();
    for draw in random_numbers(count, seed) {
        let length = text.len().min(size.window);
        let scores = autoreleasepool(|_| -> Result<Vec<f32>, Failed> {
            let last = card.filled(&text[text.len() - length..])?;
            card.send(|work| Run { work, size, weights: &on_card, memory: &memory, pieces: 1, length }.forward(&last)).wait();
            Ok(memory.scores.read())
        })?;
        let scores: Vec<f64> = scores[(length - 1) * size.tokens..length * size.tokens].iter().zip(bias).map(|(&x, &b)| (x + b) as f64).collect();
        if !scores.iter().all(|x| x.is_finite()) {
            return Err("Overflow");
        }
        text.push(drawn(&scores, temperature, draw) as u32);
    }
    Ok(text.split_off(start.len()))
}

fn power(x: f64, exponent: usize) -> f64 {
    (0..exponent).fold(1.0, |out, _| out * x)
}

// Kawałki tekstu i to, co po każdym tokenie naprawdę następuje.
struct Batch {
    tokens: Vec<u32>,
    text: Numbers,
    actual: Numbers,
}

impl Batch {
    fn new(card: &Card, text: &[u32], starts: &[usize], length: usize) -> Result<Batch, Failed> {
        let take = |shift: usize| -> Vec<u32> { starts.iter().flat_map(|&start| &text[start + shift..start + shift + length]).copied().collect() };
        let tokens = take(0);
        Ok(Batch { text: card.filled(&tokens)?, actual: card.filled(&take(1))?, tokens })
    }
}

// Numery wierszy ułożone według tokenu i miejsce, od którego zaczyna się każdy token. Dzięki temu karta dodaje poprawki
// zawsze w tej samej kolejności, więc ta sama nauka daje te same liczby.
fn groups(text: &[u32], tokens: usize) -> (Vec<u32>, Vec<u32>) {
    let mut ends = vec![0; tokens + 1];
    for &token in text {
        ends[token as usize + 1] += 1;
    }
    for i in 0..tokens {
        ends[i + 1] += ends[i];
    }
    let (mut next, mut rows) = (ends.clone(), vec![0; text.len()]);
    for (row, &token) in text.iter().enumerate() {
        rows[next[token as usize] as usize] = row as u32;
        next[token as usize] += 1;
    }
    (ends, rows)
}

// Tablice na wszystko, co model liczy po drodze. Następny krok używa ich od nowa.
struct Memory {
    layers: Vec<LayerMemory>,
    values: Floats,
    even: Floats,
    spread: Floats,
    level: Floats,
    scores: Floats,
    // Błędy: o ile zmienia się błąd modelu, gdy rośnie każda liczba. Nauka potrzebuje ich tylko dla jednej warstwy naraz.
    errors: Floats,
    level_errors: Floats,
    middle_errors: Floats,
    part_errors: Floats,
    mixed_errors: Floats,
    wide_errors: Floats,
    asked_errors: Floats,
    look_errors: Floats,
}

// Normalizacja przed każdą z dwóch części warstwy, a potem sama część. mask: co usuwa dropout.
struct LayerMemory {
    even: [Floats; 2],
    spread: [Floats; 2],
    level: [Floats; 2],
    asked: Floats,
    shares: Floats,
    kept: Floats,
    mixed: Floats,
    middle: Floats,
    wide: Floats,
    look_mask: Floats,
    join_mask: Floats,
    narrow_mask: Floats,
}

impl Memory {
    fn new(card: &Card, size: Size, pieces: usize, learns: bool) -> Result<Memory, Failed> {
        let rows = pieces * size.window;
        let table = |cols: usize| card.buffer::<f32>(rows * cols);
        let back = |cols: usize| card.buffer::<f32>(if learns { rows * cols } else { 0 });
        let (width, looks) = (size.width, size.heads * size.window);
        let layer = |_| -> Result<LayerMemory, Failed> {
            Ok(LayerMemory {
                even: [table(width)?, table(width)?],
                spread: [table(1)?, table(1)?],
                level: [table(width)?, table(width)?],
                asked: table(3 * width)?,
                shares: table(looks)?,
                kept: table(looks)?,
                mixed: table(width)?,
                middle: table(width)?,
                wide: table(4 * width)?,
                look_mask: table(looks)?,
                join_mask: table(width)?,
                narrow_mask: table(width)?,
            })
        };
        Ok(Memory {
            layers: (0..size.layers).map(layer).collect::<Result<_, _>>()?,
            values: table(width)?,
            even: table(width)?,
            spread: table(1)?,
            level: table(width)?,
            scores: table(size.tokens)?,
            errors: back(width)?,
            level_errors: back(width)?,
            middle_errors: back(width)?,
            part_errors: back(width)?,
            mixed_errors: back(width)?,
            wide_errors: back(4 * width)?,
            asked_errors: back(3 * width)?,
            look_errors: back(looks)?,
        })
    }

    // Maski, które niczego nie usuwają.
    fn keep_all(&self, work: &Work) {
        for mask in self.layers.iter().flat_map(|x| [&x.look_mask, &x.join_mask, &x.narrow_mask]) {
            work.each("fill", &[mask.into()], &[1f32.to_bits()], [mask.len(), 1, 1]);
        }
    }
}

// Macierz w tablicy: gdzie się zaczyna i o ile liczb dalej jest następny wiersz, kolumna, kawałek tekstu i część atencji.
#[derive(Clone, Copy)]
struct View<'a> {
    of: &'a Floats,
    start: usize,
    row: usize,
    col: usize,
    piece: usize,
    head: usize,
}

impl<'a> View<'a> {
    fn turned(self) -> View<'a> {
        View { row: self.col, col: self.row, ..self }
    }

    fn numbers(&self) -> [u32; 5] {
        [self.start, self.row, self.col, self.piece, self.head].map(|x| x as u32)
    }
}

fn table(of: &Floats, start: usize, cols: usize) -> View<'_> {
    View { of, start, row: cols, col: 1, piece: 0, head: 0 }
}

// Jeden ciąg działań na karcie.
struct Run<'a> {
    work: &'a Work<'a>,
    size: Size,
    weights: &'a Floats,
    memory: &'a Memory,
    pieces: usize,
    length: usize,
}

// Gdzie w wagach zaczynają się części warstwy. Normalizacja ma najpierw mnożniki, a za nimi przesunięcia.
struct Places {
    norm: [usize; 2],
    look: usize,
    join: usize,
    join_bias: usize,
    wide: usize,
    wide_bias: usize,
    narrow: usize,
    narrow_bias: usize,
}

impl Places {
    fn new(size: Size, number: usize) -> Places {
        let (width, square) = (size.width, size.width * size.width);
        let first = (size.tokens + size.window) * width + number * size.layer();
        let look = first + 2 * width;
        let join = look + 3 * square;
        let second = join + square + width;
        let wide = second + 2 * width;
        let narrow = wide + 4 * square + 4 * width;
        Places { norm: [first, second], look, join, join_bias: join + square, wide, wide_bias: wide + 4 * square, narrow, narrow_bias: narrow + 4 * square }
    }
}

impl Run<'_> {
    fn rows(&self) -> usize {
        self.pieces * self.length
    }

    fn shape(&self) -> [u32; 4] {
        [self.size.tokens, self.size.width, self.size.heads, self.length].map(|x| x as u32)
    }

    // c = a * b, osobno dla każdej z groups grup. sides: wiersze wyniku, wspólny bok i kolumny wyniku.
    fn multiply(&self, a: View, b: View, c: View, sides: [usize; 3], groups: usize) {
        let [rows, inner, cols] = sides;
        let mut numbers = [rows, cols, inner, self.size.heads].map(|x| x as u32).to_vec();
        numbers.extend([a, b, c].iter().flat_map(View::numbers));
        let slots = [a.of.into(), b.of.into(), c.of.into()];
        let flat = |x: &View| x.row == 1 || x.col == 1;
        if sides.iter().all(|x| x % 8 == 0) && flat(&a) && flat(&b) && c.col == 1 {
            let name = match (a.col == 1, b.col == 1) {
                (true, true) => "multiply_plain_plain",
                (true, false) => "multiply_plain_turned",
                (false, true) => "multiply_turned_plain",
                (false, false) => "multiply_turned_turned",
            };
            // Rozmiar kawałka wyniku jest ten sam co w kernels.metal: DOWN i ACROSS kwadratów 8 na 8.
            self.work.groups(name, &slots, &numbers, [cols.div_ceil(2 * 8), rows.div_ceil(4 * 8), groups]);
        } else {
            self.work.each("multiply", &slots, &numbers, [cols, rows, groups]);
        }
    }

    // Wynik warstwy, która z cols liczb robi outputs. Jej wagi zaczynają się w place, po cols na każdą liczbę wyniku.
    fn weighted(&self, values: &Floats, cols: usize, place: usize, outputs: usize, out: &Floats) {
        self.multiply(table(values, 0, cols), table(self.weights, place, cols).turned(), table(out, 0, outputs), [self.rows(), cols, outputs], 1);
    }

    // O ile zmienia się błąd, gdy rośnie wejście tej samej warstwy.
    fn input_slopes(&self, errors: &Floats, outputs: usize, place: usize, cols: usize, out: &Floats) {
        self.multiply(table(errors, 0, outputs), table(self.weights, place, cols), table(out, 0, cols), [self.rows(), outputs, cols], 1);
    }

    // Poprawki wag tej samej warstwy.
    fn weight_slopes(&self, errors: &Floats, outputs: usize, values: &Floats, cols: usize, slopes: &Floats, place: usize) {
        self.multiply(table(errors, 0, outputs).turned(), table(values, 0, cols), table(slopes, place, cols), [outputs, self.rows(), cols], 1);
    }

    fn bias_slopes(&self, errors: &Floats, cols: usize, slopes: &Floats, place: usize) {
        self.work.groups("column_sums", &[errors.into(), slopes.from(place)], &[self.rows() as u32, cols as u32], [cols, 1, 1]);
    }

    fn norm_slopes(&self, errors: &Floats, even: &Floats, slopes: &Floats, place: usize) {
        let width = self.size.width;
        self.work.groups("norm_slopes", &[errors.into(), even.into(), slopes.from(place)], &[self.rows() as u32, width as u32], [width, 1, 1]);
    }

    fn normalize(&self, values: &Floats, place: usize, even: &Floats, spread: &Floats, level: &Floats) {
        self.work.each("normalize", &[values.into(), self.weights.from(place), even.into(), spread.into(), level.into()], &self.shape(), [self.rows(), 1, 1]);
    }

    // before: co dodać do wyniku, bo warstwa dodaje swój wynik do tego, co dostała.
    fn normalize_back(&self, errors: &Floats, even: &Floats, spread: &Floats, place: usize, before: Option<&Floats>, out: &Floats) {
        let slots = [errors.into(), even.into(), spread.into(), self.weights.from(place), before.unwrap_or(errors).into(), out.into()];
        self.work.each("normalize_back", &slots, &[self.size.width as u32, before.is_some() as u32], [self.rows(), 1, 1]);
    }

    fn times(&self, a: &Floats, b: &Floats, out: &Floats) {
        self.work.each("times", &[a.into(), b.into(), out.into()], &[], [self.rows() * self.size.width, 1, 1]);
    }

    fn add_part(&self, part: &Floats, bias: usize, mask: &Floats, before: &Floats, out: &Floats) {
        let slots: [Slot; 5] = [part.into(), self.weights.from(bias), mask.into(), before.into(), out.into()];
        self.work.each("add_part", &slots, &[self.size.width as u32], [self.rows() * self.size.width, 1, 1]);
    }

    // Ten sam seed usuwa te same liczby co w soai.
    fn drop_some(&self, dropout: f64, seed: i64) {
        let limit = (dropout * 2147483647.0).ceil() as u32;
        let scale = (1.0 / (1.0 - dropout)) as f32;
        for (number, layer) in self.memory.layers.iter().enumerate() {
            let seed = mix(seed, number as i64);
            for (k, mask) in [&layer.look_mask, &layer.join_mask, &layer.narrow_mask].into_iter().enumerate() {
                let numbers = [mask.len() as u32, mix(seed, k as i64 + 1) as u32, limit, scale.to_bits()];
                self.work.each("random_mask", &[mask.into()], &numbers, [mask.len().div_ceil(128), 1, 1]);
            }
        }
    }

    // Jeden z trzech opisów tokenu z asked, podzielony na części atencji: 0 to czego szuka, 1 czym się zgłasza, 2 co przekazuje.
    fn asked<'a>(&self, of: &'a Floats, kind: usize) -> View<'a> {
        let width = self.size.width;
        View { of, start: kind * width, row: 3 * width, col: 1, piece: self.length * 3 * width, head: width / self.size.heads }
    }

    // Zwykła tablica o width kolumnach, tak samo podzielona.
    fn split<'a>(&self, of: &'a Floats) -> View<'a> {
        let width = self.size.width;
        View { of, start: 0, row: width, col: 1, piece: self.length * width, head: width / self.size.heads }
    }

    // Kto na kogo patrzy: dla każdego tokenu i każdej części atencji wiersz o length liczbach.
    fn looks<'a>(&self, of: &'a Floats) -> View<'a> {
        let heads = self.size.heads;
        View { of, start: 0, row: heads * self.length, col: 1, piece: self.length * heads * self.length, head: self.length }
    }

    // Model w przód. Na końcu w scores jest wyjście bez przesunięć, bo te dodaje dopiero liczenie błędu.
    fn forward(&self, text: &Numbers) {
        let (m, size, rows) = (self.memory, self.size, self.rows());
        let (width, heads) = (size.width, size.heads);
        let (part, groups, length) = (width / heads, self.pieces * heads, self.length);
        self.work.each("describe", &[self.weights.into(), text.into(), (&m.values).into()], &self.shape(), [width, rows, 1]);
        for (number, x) in m.layers.iter().enumerate() {
            let places = Places::new(size, number);
            self.normalize(&m.values, places.norm[0], &x.even[0], &x.spread[0], &x.level[0]);
            self.weighted(&x.level[0], width, places.look, 3 * width, &x.asked);
            self.multiply(self.asked(&x.asked, 0), self.asked(&x.asked, 1).turned(), self.looks(&x.shares), [length, part, length], groups);
            self.work.each("look_shares", &[(&x.shares).into(), (&x.look_mask).into(), (&x.kept).into()], &self.shape(), [rows * heads, 1, 1]);
            self.multiply(self.looks(&x.kept), self.asked(&x.asked, 2), self.split(&x.mixed), [length, length, part], groups);
            self.weighted(&x.mixed, width, places.join, width, &x.middle);
            self.add_part(&x.middle, places.join_bias, &x.join_mask, &m.values, &x.middle);
            self.normalize(&x.middle, places.norm[1], &x.even[1], &x.spread[1], &x.level[1]);
            self.weighted(&x.level[1], width, places.wide, 4 * width, &x.wide);
            self.work.each("positive", &[(&x.wide).into(), self.weights.from(places.wide_bias)], &[4 * width as u32], [rows * 4 * width, 1, 1]);
            self.weighted(&x.wide, 4 * width, places.narrow, width, &m.values);
            self.add_part(&m.values, places.narrow_bias, &x.narrow_mask, &x.middle, &m.values);
        }
        self.normalize(&m.values, size.end(), &m.even, &m.spread, &m.level);
        self.weighted(&m.level, width, size.end() + 2 * width, size.tokens, &m.scores);
    }

    // Od błędu z powrotem do wejścia. Poprawka każdej wagi trafia w slopes na to samo miejsce co waga.
    fn back(&self, batch: &Batch, groups: &Numbers, rows_by_token: &Numbers, slopes: &Floats) {
        let (m, size, rows) = (self.memory, self.size, self.rows());
        let (width, heads, tokens, length) = (size.width, size.heads, size.tokens, self.length);
        let (part, looks) = (width / heads, self.pieces * heads);
        let output = size.end() + 2 * width;
        let bias = output + tokens * width;
        self.work.each("score_errors", &[(&m.scores).into(), self.weights.from(bias), (&batch.actual).into()], &[tokens as u32, rows as u32], [rows, 1, 1]);
        self.weight_slopes(&m.scores, tokens, &m.level, width, slopes, output);
        self.bias_slopes(&m.scores, tokens, slopes, bias);
        self.input_slopes(&m.scores, tokens, output, width, &m.level_errors);
        self.norm_slopes(&m.level_errors, &m.even, slopes, size.end());
        self.normalize_back(&m.level_errors, &m.even, &m.spread, size.end(), None, &m.errors);
        for (number, x) in m.layers.iter().enumerate().rev() {
            let places = Places::new(size, number);
            // Druga część warstwy: każdy token osobno.
            self.times(&m.errors, &x.narrow_mask, &m.part_errors);
            self.weight_slopes(&m.part_errors, width, &x.wide, 4 * width, slopes, places.narrow);
            self.bias_slopes(&m.part_errors, width, slopes, places.narrow_bias);
            self.input_slopes(&m.part_errors, width, places.narrow, 4 * width, &m.wide_errors);
            self.work.each("where_positive", &[(&m.wide_errors).into(), (&x.wide).into()], &[], [rows * 4 * width, 1, 1]);
            self.weight_slopes(&m.wide_errors, 4 * width, &x.level[1], width, slopes, places.wide);
            self.bias_slopes(&m.wide_errors, 4 * width, slopes, places.wide_bias);
            self.input_slopes(&m.wide_errors, 4 * width, places.wide, width, &m.level_errors);
            self.norm_slopes(&m.level_errors, &x.even[1], slopes, places.norm[1]);
            self.normalize_back(&m.level_errors, &x.even[1], &x.spread[1], places.norm[1], Some(&m.errors), &m.middle_errors);
            // Pierwsza część: atencja.
            self.times(&m.middle_errors, &x.join_mask, &m.part_errors);
            self.weight_slopes(&m.part_errors, width, &x.mixed, width, slopes, places.join);
            self.bias_slopes(&m.part_errors, width, slopes, places.join_bias);
            self.input_slopes(&m.part_errors, width, places.join, width, &m.mixed_errors);
            let (asked, mixed, look) = (|kind| self.asked(&x.asked, kind), self.split(&m.mixed_errors), self.looks(&m.look_errors));
            let out = |kind| self.asked(&m.asked_errors, kind);
            self.multiply(self.looks(&x.kept).turned(), mixed, out(2), [length, length, part], looks);
            self.multiply(mixed, asked(2).turned(), look, [length, part, length], looks);
            self.work.each("look_back", &[(&x.shares).into(), (&x.look_mask).into(), (&m.look_errors).into()], &self.shape(), [rows * heads, 1, 1]);
            self.multiply(look, asked(1), out(0), [length, length, part], looks);
            self.multiply(look.turned(), asked(0), out(1), [length, length, part], looks);
            self.weight_slopes(&m.asked_errors, 3 * width, &x.level[0], width, slopes, places.look);
            self.input_slopes(&m.asked_errors, 3 * width, places.look, width, &m.level_errors);
            self.norm_slopes(&m.level_errors, &x.even[0], slopes, places.norm[0]);
            self.normalize_back(&m.level_errors, &x.even[0], &x.spread[0], places.norm[0], Some(&m.middle_errors), &m.errors);
        }
        self.work.each("token_slopes", &[(&m.errors).into(), groups.into(), rows_by_token.into(), slopes.into()], &[width as u32], [width, tokens, 1]);
        let numbers = [width as u32, length as u32, self.pieces as u32];
        self.work.each("place_slopes", &[(&m.errors).into(), slopes.from(tokens * width)], &numbers, [width, size.window, 1]);
    }
}
