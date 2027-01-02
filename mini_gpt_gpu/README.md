# mini_gpt_gpu

Uczy ten sam model co [mini_gpt](../mini_gpt/), ale na karcie graficznej komputera Apple. Nauka na całym „Panu Tadeuszu” trwa 54 sekundy, a na samym procesorze ponad pół godziny.

Program tylko uczy. Nauczony model zapisuje w katalogu `mini_gpt`, a teksty pisze nim `mini_gpt`.

- [src/main.sowa](src/main.sowa): specyfikacja programu i rozmiar modelu.
- [src/gpu.sowa](src/gpu.sowa): nauka i błąd modelu liczone na karcie.
- [impl/](impl/): kod.
- [tests/](tests/): dalsze testy. Sprawdzają też, czy karta daje to samo co procesor.
- [sowa.toml](sowa.toml): `files` to katalog `mini_gpt`, a `[libraries]` podaje biblioteki [soai](https://github.com/sowalang/soai) i [soai_gpu](../soai_gpu/).

## Uruchomienie

Potrzebny jest komputer Mac z procesorem Apple (M1 albo nowszym), [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md) i Rust.

Ścieżkę do tekstu podaje się względem katalogu `mini_gpt`. Próbka jest w repozytorium, a skąd wziąć całego „Pana Tadeusza”, mówi [README mini_gpt](../mini_gpt/README.md#uruchomienie).

```sh
sowa run --release mini_gpt_gpu -- sample/pan_tadeusz_1.txt 300
sowa run --release mini_gpt -- write "Litwo! Ojczyzno "
```

Nauka zastępuje poprzedni model w `mini_gpt/results/model.json`.

Sowa ostrzega przy każdym uruchomieniu, że `soai_gpu` jest w Ruście. Kompilator nie sprawdza takiego kodu, więc nie wie, czy czyta pliki albo łączy się z siecią. Ta biblioteka tego nie robi.

## Wynik

```
$ sowa run --release mini_gpt_gpu -- data/pan-tadeusz.txt 3000
Krok 0: błąd 4.529, na nowym tekście 4.529
Krok 300: błąd 2.397, na nowym tekście 2.431
Krok 600: błąd 2.131, na nowym tekście 2.198
Krok 900: błąd 2.008, na nowym tekście 2.092
Krok 1200: błąd 1.928, na nowym tekście 2.023
Krok 1500: błąd 1.874, na nowym tekście 1.98
Krok 1800: błąd 1.824, na nowym tekście 1.936
Krok 2100: błąd 1.79, na nowym tekście 1.914
Krok 2400: błąd 1.743, na nowym tekście 1.878
Krok 2700: błąd 1.72, na nowym tekście 1.862
Krok 3000: błąd 1.693, na nowym tekście 1.848
Model jest w mini_gpt/results/model.json.
```

`mini_gpt` kończy z błędem 1,691 i 1,844. Karta liczy na liczbach 32-bitowych, a procesor na 64-bitowych. Różnice są na początku bardzo małe, ale rosną z każdym krokiem. Dwa uruchomienia na karcie dają ten sam wynik.

Czas na Apple M3 Ultra, na którym działały też inne programy:

| | jeden krok | 3000 kroków |
|---|---|---|
| `mini_gpt`, procesor w wielu wątkach | 0,70 s | ok. 36 minut (policzone z 20 kroków) |
| `mini_gpt_gpu`, karta graficzna | 0,018 s | 54 s |

Na karcie jest więc ok. 40 razy szybciej. Program zajmuje 0,7 GB pamięci.

## Sprawdzenie

```sh
sowa check mini_gpt_gpu
sowa test --release mini_gpt_gpu
```

Na komputerze bez karty Apple testy karty przechodzą, ale niczego nie sprawdzają.
