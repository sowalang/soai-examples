// Pliki .npy i losowanie, takie samo jak w bibliotece soai.

// Liczba wierszy i same liczby. Czyta tylko to, co pisze soai.write_npy: liczby 64-bitowe ułożone wierszami.
pub fn read_npy(file: &[u8]) -> Option<(usize, Vec<f32>)> {
    if file.get(..8)? != b"\x93NUMPY\x01\x00" {
        return None;
    }
    let size = u16::from_le_bytes(file.get(8..10)?.try_into().ok()?) as usize;
    let header = std::str::from_utf8(file.get(10..10 + size)?).ok()?;
    if !header.contains("'descr': '<f8'") || !header.contains("'fortran_order': False") {
        return None;
    }
    let shape = header.split_once("'shape': (")?.1.split_once(')')?.0;
    let mut sides = shape.split(',').map(|x| x.trim().parse::<usize>());
    let (rows, cols) = (sides.next()?.ok()?, sides.next()?.ok()?);
    let data = &file[10 + size..];
    if rows.checked_mul(cols)?.checked_mul(8)? != data.len() {
        return None;
    }
    Some((rows, data.chunks_exact(8).map(|x| f64::from_le_bytes(x.try_into().unwrap()) as f32).collect()))
}

// Liczby 32-bitowe, bo takie są na karcie. Wszystkie wiersze mają tyle samo liczb.
pub fn write_npy(rows: &[&[f32]]) -> Vec<u8> {
    let mut header = format!("{{'descr': '<f4', 'fortran_order': False, 'shape': ({}, {}), }}", rows.len(), rows[0].len());
    while (header.len() + 11) % 64 != 0 {
        header.push(' ');
    }
    header.push('\n');
    let mut out = b"\x93NUMPY\x01\x00".to_vec();
    out.extend((header.len() as u16).to_le_bytes());
    out.extend(header.as_bytes());
    out.extend(rows.iter().flat_map(|row| row.iter()).flat_map(|x| x.to_le_bytes()));
    out
}

pub fn next_random(state: i64) -> i64 {
    state * 48271 % 2147483647
}

pub fn mix(seed: i64, number: i64) -> i64 {
    next_random(next_random((seed % 1000000007 * 31 + number % 1000000007 * 69621 + 17) % 2147483646 + 1))
}

// Liczby od 0 do 1, te same co z random_numbers w soai.
pub fn random_numbers(count: usize, seed: i64) -> Vec<f64> {
    let mut state = mix(seed, 5);
    (0..count)
        .map(|_| {
            state = next_random(state);
            (state - 1) as f64 / 2147483646.0
        })
        .collect()
}

// Numer wylosowany według szans, tak jak drawn w soai. draw to liczba losowa od 0 do 1.
pub fn drawn(scores: &[f64], temperature: f64, draw: f64) -> usize {
    let best = (1..scores.len()).fold(0, |best, i| if scores[i] > scores[best] { i } else { best });
    if temperature == 0.0 {
        return best;
    }
    // Różnica większa niż 800 daje szansę 0, więc ucięcie nic nie zmienia, a dzielenie nie wyjdzie poza f64.
    let powers: Vec<f64> = scores.iter().map(|&x| ((x - scores[best]).max(-800.0 * temperature) / temperature).exp()).collect();
    let total: f64 = powers.iter().sum();
    let mut left = draw;
    for (i, power) in powers.iter().enumerate().take(scores.len() - 1) {
        left -= power / total;
        if left < 0.0 {
            return i;
        }
    }
    scores.len() - 1
}

// Losowe numery od 0 do limit - 1: od których miejsc tekstu zaczynają się kawałki.
pub fn random_places(count: usize, limit: usize, seed: i64) -> Vec<usize> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = next_random(state);
            state as usize % limit
        })
        .collect()
}
