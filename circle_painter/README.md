# circle_painter

Zadanie [„Optymalizator malarza”](https://github.com/OlimpiadaAI/III-OlimpiadaAI/tree/main/2_etap/optymalizator_malarza) z III Olimpiady Sztucznej Inteligencji, rozwiązane w całości w języku [Sowa](https://github.com/sowalang/sowa): bez PyTorcha, numpy i kodu w Ruście. Obraz powstał z 10 półprzezroczystych kół, które się zasłaniają. Program dostaje sam obraz i szuka tych kół: środka, promienia, koloru i krycia każdego z nich.

| | 000 | 001 | 002 |
|---|---|---|---|
| Obraz | ![obraz z dziesięciu kolorowych kół](assets/000_original.png) | ![drugi obraz z dziesięciu kół](assets/001_original.png) | ![trzeci obraz z dziesięciu kół](assets/002_original.png) |
| Namalowany z odnalezionych kół | ![prawie taki sam obraz](assets/000_restored.png) | ![prawie taki sam drugi obraz](assets/001_restored.png) | ![prawie taki sam trzeci obraz](assets/002_restored.png) |

Wynik na 10 obrazach walidacyjnych z zadania:

```
$ sowa run --release circle_painter -- data/val
000: błąd 0.001018
001: błąd 0.000935
002: błąd 0.001443
003: błąd 0.001153
004: błąd 0.002808
005: błąd 0.000243
006: błąd 0.000297
007: błąd 0.000593
008: błąd 0.000793
009: błąd 0.000889
Średni błąd: 0.001017, 100 na 100 punktów. Koła i obrazy są w results/.
```

Komplet punktów jest za błąd do 0,01. Na 50 obrazach treningowych średni błąd to 0,00127, a największy 0,0051. Renderer i wzór na punkty z notatnika zadania, przepisane na Pythona, dają dla zapisanych kół błąd 0,001018 i też 100 punktów. Program czyta obrazy z PPM, czyli zaokrąglone do bajtów, stąd różnica na ostatnim miejscu. Zbioru testowego organizatorzy nie udostępniają.

Zadanie daje 5 minut na 10 obrazów. Na Apple M3 Ultra trwa to 1,3 s, a na jednym rdzeniu 6 s.

Program wstawia koła po jednym i dla każdego miejsca od razu wylicza najlepszy kolor i krycie. Jak to działa i czego nie gwarantuje, mówi [method.md](docs/method.md).

- [src/main.sowa](src/main.sowa): specyfikacja programu: czytanie obrazów i punkty.
- [src/circles.sowa](src/circles.sowa): koła, ich rysowanie i szukanie.
- [src/pictures.sowa](src/pictures.sowa): obrazy PPM i zamiana na tablice.
- [impl/](impl/): kod.
- [tests/](tests/): dalsze testy, także całego programu na małych obrazach.
- [sowa.toml](sowa.toml): `[libraries]` podaje adres, wersję, commit i hash biblioteki [soai](https://github.com/sowalang/soai), z której są tablice i błąd średniokwadratowy. Ona też jest w Sowie, a jej źródła pobierają się same przy pierwszym uruchomieniu.

## Uruchomienie

Potrzebny jest [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md).

W [sample/](sample/) są trzy obrazy z tabelki wyżej, więc program działa od razu po sklonowaniu. Nie pochodzą z zadania: powstały dla tego repozytorium z losowych kół, według wzoru z zadania.

```
$ sowa run --release circle_painter -- sample
000: błąd 0.0005
001: błąd 0.000946
002: błąd 0.000182
Średni błąd: 0.000543, 100 na 100 punktów. Koła i obrazy są w results/.
```

Obrazów z zadania nie ma w repozytorium. Są w pliku `train_validation_sets.npz` od organizatorów. Ten program czyta tylko PPM, więc trzeba je raz w nim zapisać. Zapisz ten fragment jako `to_ppm.py` i uruchom `python to_ppm.py train_validation_sets.npz circle_painter/data`:

```python
import pathlib, sys, numpy

data = numpy.load(sys.argv[1])
for folder, key in (("train", "X_train"), ("val", "X_validation")):
    out = pathlib.Path(sys.argv[2], folder)
    out.mkdir(parents=True, exist_ok=True)
    for i, picture in enumerate(data[key]):
        pixels = (picture.transpose(1, 2, 0) * 255).round().astype("uint8")
        header = f"P6\n{pixels.shape[1]} {pixels.shape[0]}\n255\n".encode()
        (out / f"{i:03}.ppm").write_bytes(header + pixels.tobytes())
```

## Sprawdzenie

```sh
sowa check circle_painter
sowa test circle_painter
```

## Licencja

- Kod oraz obrazy w [assets/](assets/) i [sample/](sample/): [MIT](../LICENSE).
- Treść zadania: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Nie ma jej w tym repozytorium.
