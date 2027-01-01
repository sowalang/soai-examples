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
Krok 0: błąd 4.283, na nowym tekście 4.282
Krok 300: błąd 2.543, na nowym tekście 2.608
Model jest w results/model.json.
$ sowa run --release mini_gpt -- write "Litwo! Ojczyzno "
```

Im mniejszy błąd, tym lepiej model zgaduje następny znak. `write` pisze trzy teksty: ostrożny, zwyczajny i śmiały. Więcej kroków daje lepszy tekst.

`train` przyjmuje każdy plik tekstowy, który ma co najmniej 100 znaków. Nowa nauka zastępuje poprzedni model w `results/model.json`.

Całego „Pana Tadeusza” nie ma w repozytorium. Zapisz [tekst z Wolnych Lektur](https://wolnelektury.pl/media/book/txt/pan-tadeusz.txt) jako `mini_gpt/data/pan-tadeusz.txt`.

## Sprawdzenie

```sh
sowa check mini_gpt
sowa test mini_gpt
```

## Licencja

- Kod: [MIT](../LICENSE).
- Tekst w [sample/](sample/): Adam Mickiewicz, „Pan Tadeusz”, domena publiczna, wzięty z [Wolnych Lektur](https://wolnelektury.pl/katalog/lektura/pan-tadeusz/).
- Treść ćwiczenia: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Nie ma jej w tym repozytorium.
