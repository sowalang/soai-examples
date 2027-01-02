# mini_gpt_gpu

Mały GPT z [mini_gpt](../mini_gpt/), tylko uczony na karcie graficznej komputera Apple i prawie 6 razy większy. Na całym „Panu Tadeuszu” uczy się w 6 minut, a potem pisze dalszy ciąg tekstu, też na karcie.

Nauczony model zapisuje w katalogu `mini_gpt`, tam gdzie `mini_gpt`.

- [src/main.sowa](src/main.sowa): specyfikacja programu i rozmiar modelu.
- [src/gpu.sowa](src/gpu.sowa): nauka, błąd modelu i pisanie liczone na karcie.
- [impl/](impl/): kod.
- [tests/](tests/): dalsze testy. Sprawdzają też, czy karta daje to samo co procesor.
- [sowa.toml](sowa.toml): `files` to katalog `mini_gpt`, a `[libraries]` podaje biblioteki [soai](https://github.com/sowalang/soai) i [soai_gpu](../soai_gpu/).

## Uruchomienie

Potrzebny jest komputer Mac z procesorem Apple (M1 albo nowszym), [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md) i Rust.

Ścieżkę do tekstu podaje się względem katalogu `mini_gpt`. Próbka jest w repozytorium, a skąd wziąć całego „Pana Tadeusza”, mówi [README mini_gpt](../mini_gpt/README.md#uruchomienie).

```sh
sowa run --release mini_gpt_gpu -- sample/pan_tadeusz_1.txt 300
sowa run --release mini_gpt_gpu -- write "Litwo! Ojczyzno "
```

Nauka zastępuje poprzedni model w `mini_gpt/results/model.json`. `write` pisze trzy teksty po 300 znaków, tak jak w `mini_gpt`: ostrożny, zwyczajny i śmiały.

Sowa ostrzega przy każdym uruchomieniu, że `soai_gpu` jest w Ruście. Kompilator nie sprawdza takiego kodu, więc nie wie, czy czyta pliki albo łączy się z siecią. Ta biblioteka tego nie robi.

## Model

Od 100 tysięcy znaków tekstu model ma 6 warstw po 256 liczb i patrzy na 128 ostatnich znaków. W `mini_gpt` ma 4 warstwy po 128 liczb i patrzy na 64 znaki. Krótszy tekst, np. próbka, uczy taki sam mały model jak w `mini_gpt`.

Duży model szybko uczy się tekstu na pamięć, dlatego przy każdej poprawce wyłącza się w nim 30% liczb, a w `mini_gpt` 10%. Przy 10% najlepiej zgadywał nowy tekst po 1500 krokach (błąd 1,765), a po 5000 krokach już tylko z błędem 2,366. Przy 20% najlepszy był po 2400 krokach (1,72).

## Wynik

```
$ sowa run --release mini_gpt_gpu -- data/pan-tadeusz.txt 3000
Krok 0: błąd 4.583, na nowym tekście 4.585
Krok 300: błąd 2.458, na nowym tekście 2.496
Krok 600: błąd 2.139, na nowym tekście 2.216
Krok 900: błąd 1.903, na nowym tekście 2.018
Krok 1200: błąd 1.761, na nowym tekście 1.904
Krok 1500: błąd 1.649, na nowym tekście 1.826
Krok 1800: błąd 1.576, na nowym tekście 1.78
Krok 2100: błąd 1.517, na nowym tekście 1.75
Krok 2400: błąd 1.457, na nowym tekście 1.723
Krok 2700: błąd 1.419, na nowym tekście 1.712
Krok 3000: błąd 1.372, na nowym tekście 1.702
Model jest w mini_gpt/results/model.json.
```

Mały model z `mini_gpt` kończy z błędem 1,691 i 1,844. Duży lepiej zna tekst, na którym się uczył, i lepiej zgaduje nowy.

Karta liczy na liczbach 32-bitowych, a procesor na 64-bitowych. Różnice są na początku bardzo małe, ale rosną z każdym krokiem. Dwa uruchomienia na karcie dają ten sam wynik.

Przy temperaturze 0,5 model pisze tak:

```
Litwo! Ojczyzno pan w tym szlachcic zapału!
Wiedziałem, że tak w niebie miał się na nim sami,
Że się może w kaplicy zamku nim wiedział,
Że jestem w niebios czy z powieści nie dostatnie się —
Powtarzał — krzyknął Podkomorzy — w karczmę —
```

Prawie wszystkie słowa są prawdziwe, model zna postacie i zapis rozmowy, ale całe zdania dalej nie mają sensu. Mały model z `mini_gpt` częściej zmyśla słowa, np. „przyszłuchy” i „krzywał”.

Czas na Apple M3 Ultra, na którym działały też inne programy:

| | jeden krok | 3000 kroków |
|---|---|---|
| model z `mini_gpt`, procesor w wielu wątkach | 0,70 s | ok. 36 minut (policzone z 20 kroków) |
| model z `mini_gpt`, karta graficzna (poprzednia wersja programu) | 0,018 s | 54 s |
| duży model, karta graficzna | 0,12 s | 6 minut |

Program z dużym modelem zajmuje do 2,7 GB pamięci. `write` z wczytaniem modelu trwa 7 sekund.

## Sprawdzenie

```sh
sowa check mini_gpt_gpu
sowa test --release mini_gpt_gpu
```

Na komputerze bez karty Apple testy karty przechodzą, ale niczego nie sprawdzają.
