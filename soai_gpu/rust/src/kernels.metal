// Kod dla karty graficznej, w języku Metal. Karta uruchamia każdą funkcję kernel tysiące razy naraz: raz dla każdego
// wiersza albo liczby, a `at` i `row` mówią, dla której. Wzory są te same co w bibliotece soai, w impl/text_model.
// Skróty: width to liczba liczb opisujących token, a length to liczba tokenów w jednym kawałku tekstu.
#include <metal_stdlib>
using namespace metal;

// ---------- mnożenie macierzy ----------

// c = a * b. Dla każdej tablicy: od której liczby się zaczyna i o ile liczb dalej jest następny wiersz, następna
// kolumna, następny kawałek tekstu i następna część atencji. Zamiana wiersza z kolumną odwraca macierz.
struct View { uint start, row, col, piece, head; };
struct Multiply { uint rows, cols, inner, heads; View a, b, c; };

static uint first(constant View& v, uint number, uint heads) {
    return v.start + number / heads * v.piece + number % heads * v.head;
}

// Dla każdego rozmiaru: jedna liczba wyniku na raz.
kernel void multiply(device const float* a [[buffer(0)]], device const float* b [[buffer(1)]], device float* c [[buffer(2)]],
                     constant Multiply& m [[buffer(3)]], uint3 at [[thread_position_in_grid]]) {
    device const float* x = a + first(m.a, at.z, m.heads) + at.y * m.a.row;
    device const float* y = b + first(m.b, at.z, m.heads) + at.x * m.b.col;
    float total = 0;
    for (uint k = 0; k < m.inner; k++)
        total += x[k * m.a.col] * y[k * m.b.row];
    c[first(m.c, at.z, m.heads) + at.y * m.c.row + at.x * m.c.col] = total;
}

// To samo dla rozmiarów podzielnych przez 8, dużo szybciej: karta umie pomnożyć naraz dwa kwadraty 8 na 8. Jedna grupa
// wątków liczy DOWN na ACROSS takich kwadratów wyniku. Wynik musi mieć liczby z jednego wiersza obok siebie.
constant uint DOWN = 4;
constant uint ACROSS = 2;

template <bool turned>
static simdgroup_float8x8 square(device const float* from, uint row, uint col, uint i, uint k) {
    simdgroup_float8x8 out;
    if (turned)
        simdgroup_load(out, from + k * col + i, col, ulong2(0), true);
    else
        simdgroup_load(out, from + i * row + k, row);
    return out;
}

template <bool a_turned, bool b_turned>
kernel void multiply_squares(device const float* a [[buffer(0)]], device const float* b [[buffer(1)]], device float* c [[buffer(2)]],
                             constant Multiply& m [[buffer(3)]], uint3 group [[threadgroup_position_in_grid]]) {
    const uint top = group.y * DOWN * 8, left = group.x * ACROSS * 8;
    device const float* x = a + first(m.a, group.z, m.heads);
    device const float* y = b + first(m.b, group.z, m.heads);
    device float* z = c + first(m.c, group.z, m.heads);
    const uint down = min(DOWN, (m.rows - top) / 8), across = min(ACROSS, (m.cols - left) / 8);
    simdgroup_float8x8 total[DOWN][ACROSS];
    for (uint i = 0; i < DOWN; i++)
        for (uint j = 0; j < ACROSS; j++)
            total[i][j] = make_filled_simdgroup_matrix<float, 8, 8>(0.0f);
    for (uint k = 0; k < m.inner; k += 8) {
        simdgroup_float8x8 right[ACROSS];
        for (uint j = 0; j < ACROSS; j++)
            if (j < across)
                right[j] = square<b_turned>(y, m.b.row, m.b.col, k, left + j * 8);
        for (uint i = 0; i < DOWN; i++)
            if (i < down) {
                const simdgroup_float8x8 one = square<a_turned>(x, m.a.row, m.a.col, top + i * 8, k);
                for (uint j = 0; j < ACROSS; j++)
                    if (j < across)
                        simdgroup_multiply_accumulate(total[i][j], one, right[j], total[i][j]);
            }
    }
    for (uint i = 0; i < DOWN; i++)
        for (uint j = 0; j < ACROSS; j++)
            if (i < down && j < across)
                simdgroup_store(total[i][j], z + (top + i * 8) * m.c.row + left + j * 8, m.c.row);
}

typedef decltype(multiply_squares<false, false>) Squares;
template [[host_name("multiply_plain_plain")]] kernel Squares multiply_squares<false, false>;
template [[host_name("multiply_plain_turned")]] kernel Squares multiply_squares<false, true>;
template [[host_name("multiply_turned_plain")]] kernel Squares multiply_squares<true, false>;
template [[host_name("multiply_turned_turned")]] kernel Squares multiply_squares<true, true>;

// ---------- od tekstu do szans ----------

struct Shape { uint tokens, width, heads, length; };

// Opis tokenu dodany do opisu miejsca, w którym stoi.
kernel void describe(device const float* weights [[buffer(0)]], device const uint* text [[buffer(1)]], device float* out [[buffer(2)]],
                     constant Shape& s [[buffer(3)]], uint2 at [[thread_position_in_grid]]) {
    out[at.y * s.width + at.x] = weights[text[at.y] * s.width + at.x] + weights[(s.tokens + at.y % s.length) * s.width + at.x];
}

// Normalizacja wiersza: najpierw średnia 0 i odchylenie 1, a potem mnożniki i przesunięcia z wag.
kernel void normalize(device const float* values [[buffer(0)]], device const float* weights [[buffer(1)]], device float* even [[buffer(2)]],
                      device float* spread [[buffer(3)]], device float* level [[buffer(4)]], constant Shape& s [[buffer(5)]],
                      uint row [[thread_position_in_grid]]) {
    const uint start = row * s.width;
    float mean = 0, total = 0;
    for (uint x = 0; x < s.width; x++)
        mean += values[start + x];
    mean /= s.width;
    for (uint x = 0; x < s.width; x++)
        total += (values[start + x] - mean) * (values[start + x] - mean);
    const float wide = sqrt(total / s.width + 0.00001f);
    spread[row] = wide;
    for (uint x = 0; x < s.width; x++) {
        const float one = (values[start + x] - mean) / wide;
        even[start + x] = one;
        level[start + x] = one * weights[x] + weights[s.width + x];
    }
}

// Jak bardzo token patrzy na tokeny od początku kawałka do siebie. Udziały dają razem 1, a dla późniejszych są zerami.
kernel void look_shares(device float* shares [[buffer(0)]], device const float* mask [[buffer(1)]], device float* kept [[buffer(2)]],
                        constant Shape& s [[buffer(3)]], uint row [[thread_position_in_grid]]) {
    const uint start = row * s.length, count = row / s.heads % s.length + 1;
    const float scale = 1 / sqrt(float(s.width / s.heads));
    float most = shares[start], total = 0;
    for (uint x = 1; x < count; x++)
        most = max(most, shares[start + x]);
    for (uint x = 0; x < count; x++)
        total += exp(scale * (shares[start + x] - most));
    for (uint x = 0; x < s.length; x++) {
        const float share = x < count ? exp(scale * (shares[start + x] - most)) / total : 0;
        shares[start + x] = share;
        kept[start + x] = share * mask[start + x];
    }
}

// Wynik części warstwy dodany do tego, co warstwa dostała. Maska zeruje losowe liczby (dropout).
kernel void add_part(device const float* part [[buffer(0)]], device const float* bias [[buffer(1)]], device const float* mask [[buffer(2)]],
                     device const float* before [[buffer(3)]], device float* out [[buffer(4)]], constant uint& width [[buffer(5)]],
                     uint at [[thread_position_in_grid]]) {
    out[at] = before[at] + (part[at] + bias[at % width]) * mask[at];
}

kernel void positive(device float* values [[buffer(0)]], device const float* bias [[buffer(1)]], constant uint& width [[buffer(2)]],
                     uint at [[thread_position_in_grid]]) {
    values[at] = max(values[at] + bias[at % width], 0.0f);
}

// ---------- błąd ----------

// Największa liczba wiersza i suma potęg e: z nich są szanse. Największą odejmuje się, żeby potęgi nie były za duże.
static float2 sizes(device const float* scores, device const float* bias, uint start, uint tokens) {
    float most = scores[start] + bias[0], total = 0;
    for (uint x = 1; x < tokens; x++)
        most = max(most, scores[start + x] + bias[x]);
    for (uint x = 0; x < tokens; x++)
        total += exp(scores[start + x] + bias[x] - most);
    return float2(most, total);
}

// ln(1 / szansa) prawdziwego następnego tokenu.
kernel void token_errors(device const float* scores [[buffer(0)]], device const float* bias [[buffer(1)]], device const uint* actual [[buffer(2)]],
                         device float* out [[buffer(3)]], constant uint& tokens [[buffer(4)]], uint row [[thread_position_in_grid]]) {
    const float2 size = sizes(scores, bias, row * tokens, tokens);
    out[row] = log(size.y) - (scores[row * tokens + actual[row]] + bias[actual[row]] - size.x);
}

// O ile zmienia się średni błąd, gdy rośnie każda z liczb na wyjściu: szansa, a dla prawdziwego tokenu szansa minus 1.
struct Errors { uint tokens, rows; };
kernel void score_errors(device float* scores [[buffer(0)]], device const float* bias [[buffer(1)]], device const uint* actual [[buffer(2)]],
                         constant Errors& s [[buffer(3)]], uint row [[thread_position_in_grid]]) {
    const uint start = row * s.tokens;
    const float2 size = sizes(scores, bias, start, s.tokens);
    for (uint x = 0; x < s.tokens; x++) {
        const float chance = exp(scores[start + x] + bias[x] - size.x) / size.y;
        scores[start + x] = (x == actual[row] ? chance - 1 : chance) / s.rows;
    }
}

// ---------- z powrotem, od błędu do poprawek ----------

kernel void times(device const float* a [[buffer(0)]], device const float* b [[buffer(1)]], device float* out [[buffer(2)]],
                  uint at [[thread_position_in_grid]]) {
    out[at] = a[at] * b[at];
}

// Zera tam, gdzie positive dało zero, bo mała zmiana wejścia nic tam nie zmienia.
kernel void where_positive(device float* errors [[buffer(0)]], device const float* values [[buffer(1)]], uint at [[thread_position_in_grid]]) {
    if (values[at] <= 0)
        errors[at] = 0;
}

// Normalizacja od końca. Zmiana jednej liczby zmienia też średnią i odchylenie wiersza.
struct NormBack { uint width, add; };
kernel void normalize_back(device const float* errors [[buffer(0)]], device const float* even [[buffer(1)]], device const float* spread [[buffer(2)]],
                           device const float* scales [[buffer(3)]], device const float* before [[buffer(4)]], device float* out [[buffer(5)]],
                           constant NormBack& s [[buffer(6)]], uint row [[thread_position_in_grid]]) {
    const uint start = row * s.width;
    float mean = 0, along = 0;
    for (uint x = 0; x < s.width; x++) {
        const float error = errors[start + x] * scales[x];
        mean += error;
        along += error * even[start + x];
    }
    mean /= s.width;
    along /= s.width;
    for (uint x = 0; x < s.width; x++) {
        const float one = (errors[start + x] * scales[x] - mean - along * even[start + x]) / spread[row];
        out[start + x] = s.add ? before[start + x] + one : one;
    }
}

// Sumy kolumn. Jedną kolumnę liczy grupa wątków: każdy bierze co któryś wiersz, a simd_sum dodaje ich wyniki.
struct Columns { uint rows, width; };
kernel void column_sums(device const float* values [[buffer(0)]], device float* out [[buffer(1)]], constant Columns& s [[buffer(2)]],
                        uint col [[threadgroup_position_in_grid]], uint thread_number [[thread_index_in_simdgroup]],
                        uint threads [[threads_per_simdgroup]]) {
    float total = 0;
    for (uint i = thread_number; i < s.rows; i += threads)
        total += values[i * s.width + col];
    total = simd_sum(total);
    if (thread_number == 0)
        out[col] = total;
}

// Poprawki mnożników i przesunięć z normalizacji.
kernel void norm_slopes(device const float* errors [[buffer(0)]], device const float* even [[buffer(1)]], device float* out [[buffer(2)]],
                        constant Columns& s [[buffer(3)]], uint col [[threadgroup_position_in_grid]],
                        uint thread_number [[thread_index_in_simdgroup]], uint threads [[threads_per_simdgroup]]) {
    float scale = 0, shift = 0;
    for (uint i = thread_number; i < s.rows; i += threads) {
        scale += errors[i * s.width + col] * even[i * s.width + col];
        shift += errors[i * s.width + col];
    }
    scale = simd_sum(scale);
    shift = simd_sum(shift);
    if (thread_number == 0) {
        out[col] = scale;
        out[s.width + col] = shift;
    }
}

// look_shares od końca. Większa liczba zabiera udział innym tokenom.
kernel void look_back(device const float* shares [[buffer(0)]], device const float* mask [[buffer(1)]], device float* errors [[buffer(2)]],
                      constant Shape& s [[buffer(3)]], uint row [[thread_position_in_grid]]) {
    const uint start = row * s.length, count = row / s.heads % s.length + 1;
    const float scale = 1 / sqrt(float(s.width / s.heads));
    float mean = 0;
    for (uint x = 0; x < count; x++)
        mean += shares[start + x] * errors[start + x] * mask[start + x];
    for (uint x = 0; x < s.length; x++)
        errors[start + x] = x < count ? scale * shares[start + x] * (errors[start + x] * mask[start + x] - mean) : 0;
}

// Poprawki opisów tokenów. groups mówi, gdzie w rows zaczynają się wiersze tekstu z danym tokenem.
kernel void token_slopes(device const float* errors [[buffer(0)]], device const uint* groups [[buffer(1)]], device const uint* rows [[buffer(2)]],
                         device float* out [[buffer(3)]], constant uint& width [[buffer(4)]], uint2 at [[thread_position_in_grid]]) {
    float total = 0;
    for (uint i = groups[at.y]; i < groups[at.y + 1]; i++)
        total += errors[rows[i] * width + at.x];
    out[at.y * width + at.x] = total;
}

// Poprawki opisów miejsc: każde miejsce jest raz w każdym kawałku tekstu.
struct Places { uint width, length, fragments; };
kernel void place_slopes(device const float* errors [[buffer(0)]], device float* out [[buffer(1)]], constant Places& s [[buffer(2)]],
                         uint2 at [[thread_position_in_grid]]) {
    float total = 0;
    for (uint i = 0; i < s.fragments; i++)
        total += errors[(i * s.length + at.y) * s.width + at.x];
    out[at.y * s.width + at.x] = total;
}

// ---------- losowanie i Adam ----------

static uint next_random(uint state) {
    // Reszta z dzielenia przez 2^31 - 1, ale bez dzielenia, które na karcie trwa długo.
    const ulong x = ulong(state) * 48271;
    const uint sum = uint(x & 2147483647) + uint(x >> 31);
    return sum >= 2147483647 ? sum - 2147483647 : sum;
}

static uint mix_numbers(uint seed, uint number) {
    const ulong x = ulong(seed % 1000000007) * 31 + ulong(number % 1000000007) * 69621 + 17;
    return next_random(next_random(uint(x % 2147483646) + 1));
}

// Maska dropout: zero albo liczba, przez którą mnoży się to, co zostaje. Losuje grupami po 128 liczb, jak soai.
struct Mask { uint count, seed, limit; float scale; };
kernel void random_mask(device float* out [[buffer(0)]], constant Mask& s [[buffer(1)]], uint group [[thread_position_in_grid]]) {
    uint state = mix_numbers(s.seed, group);
    const uint end = min(group * 128 + 128, s.count);
    for (uint x = group * 128; x < end; x++) {
        state = next_random(state);
        out[x] = state < s.limit ? 0 : s.scale;
    }
}

struct Adam { float speed_scale, spread_scale; };
kernel void adam(device float* weights [[buffer(0)]], device float* speed [[buffer(1)]], device float* spread [[buffer(2)]],
                 device const float* slopes [[buffer(3)]], constant Adam& s [[buffer(4)]], uint at [[thread_position_in_grid]]) {
    const float slope = slopes[at];
    const float fast = 0.9f * speed[at] + 0.1f * slope;
    const float wide = 0.999f * spread[at] + 0.001f * slope * slope;
    speed[at] = fast;
    spread[at] = wide;
    weights[at] -= fast * s.speed_scale / (sqrt(wide * s.spread_scale) + 0.00000001f);
}

kernel void fill(device float* out [[buffer(0)]], constant float& value [[buffer(1)]], uint at [[thread_position_in_grid]]) {
    out[at] = value;
}
