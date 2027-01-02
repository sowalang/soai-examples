# mini_gpt

Mały GPT w języku [Sowa](https://github.com/sowalang/sowa): uczy się na podanym tekście, a potem dopisuje dalszy ciąg znak po znaku. To ćwiczenie [„Architektura Transformer”](https://github.com/OlimpiadaAI/szkolenia/blob/main/11a_architektura_transformer.ipynb) z kursu Olimpiady Sztucznej Inteligencji, rozwiązane w całości w Sowie: bez PyTorcha, numpy i kodu w Ruście. Uczy się na „Panu Tadeuszu”.

Jak to działa, mówi [method.md](docs/method.md).

- [src/main.sowa](src/main.sowa): specyfikacja programu: polecenia i rozmiar modelu.
- [src/characters.sowa](src/characters.sowa): zamiana tekstu na numery znaków i z powrotem.
- [impl/](impl/): kod.
- [tests/](tests/): dalsze testy, także całego programu na małych tekstach.
- [sowa.toml](sowa.toml): `[libraries]` podaje bibliotekę [soai](https://github.com/sowalang/soai), z której jest model i jego uczenie. Ona też jest w Sowie, a jej źródła pobierają się same przy pierwszym uruchomieniu.

## Uruchomienie

Potrzebny jest [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md).

W [sample/](sample/) jest pierwsza księga „Pana Tadeusza”, więc program działa od razu po sklonowaniu. Tekst jest krótki, dlatego model też jest mniejszy:

```
$ sowa run --release mini_gpt -- train sample/pan_tadeusz_1.txt 300
Krok 0: błąd 4.297, na nowym tekście 4.3
Krok 300: błąd 2.532, na nowym tekście 2.591
Model jest w results/model.json.
$ sowa run --release mini_gpt -- write "Litwo! Ojczyzno "
```

Im mniejszy błąd, tym lepiej model zgaduje następny znak. `write` pisze trzy teksty: ostrożny, zwyczajny i śmiały. Więcej kroków daje lepszy tekst.

`train` przyjmuje każdy plik tekstowy, który ma co najmniej 100 znaków. Nowa nauka zastępuje poprzedni model w `results/model.json`.

Całego „Pana Tadeusza” nie ma w repozytorium. Zapisz [tekst z Wolnych Lektur](https://wolnelektury.pl/media/book/txt/pan-tadeusz.txt) jako `mini_gpt/data/pan-tadeusz.txt`.

## Wynik

Nauka na całym „Panu Tadeuszu”:

```
$ sowa run --release mini_gpt -- train data/pan-tadeusz.txt 3000
Krok 0: błąd 4.529, na nowym tekście 4.529
Krok 300: błąd 2.394, na nowym tekście 2.428
Krok 600: błąd 2.13, na nowym tekście 2.196
Krok 900: błąd 2.003, na nowym tekście 2.087
Krok 1200: błąd 1.93, na nowym tekście 2.024
Krok 1500: błąd 1.868, na nowym tekście 1.976
Krok 1800: błąd 1.822, na nowym tekście 1.937
Krok 2100: błąd 1.787, na nowym tekście 1.909
Krok 2400: błąd 1.745, na nowym tekście 1.882
Krok 2700: błąd 1.729, na nowym tekście 1.865
Krok 3000: błąd 1.691, na nowym tekście 1.844
Model jest w results/model.json.
```

Ten sam model w PyTorchu, zaczynający od innych losowych wag, kończy z błędem 1,691 i 1,841. Nauka trwała 49 minut w 12 wątkach na Apple M3 Ultra, na którym działały wtedy też inne programy, i zajęła 2,1 GB pamięci. Na karcie graficznej tego samego komputera [mini_gpt_gpu](../mini_gpt_gpu/) uczy się w 6 minut prawie 6 razy większy model, który lepiej zgaduje nowy tekst.

Przy temperaturze 0,5 model pisze tak:

```
Litwo! Ojczyzno pan z tylko zamku pole:
Przez na strzelecie po stołu i do chciał,
Pod się zatknął na głową po końce zanosi.
W tym zany wszystkich wielkiego dzień przyszłuchy,
I na drogiem nie myśliwy jej strzelce krzywał:
```

Zna długość wiersza, wielkie litery na jego początku i większość słów, ale zdania nie mają sensu. Na to potrzeba dużo większego modelu i dużo więcej tekstu.

## Sprawdzenie

```sh
sowa check mini_gpt
sowa test --release mini_gpt
```

Jeden z testów uczy model przez 20 kroków, dlatego bez `--release` testy trwają kilka minut.

## Licencja

- Kod: [MIT](../LICENSE).
- Tekst w [sample/](sample/): Adam Mickiewicz, „Pan Tadeusz”, domena publiczna, wzięty z [Wolnych Lektur](https://wolnelektury.pl/katalog/lektura/pan-tadeusz/).
- Treść ćwiczenia: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Nie ma jej w tym repozytorium.
