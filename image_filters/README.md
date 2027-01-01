# image_filters

Zadanie [„Filtry konwolucyjne”](https://github.com/OlimpiadaAI/III-OlimpiadaAI/tree/main/1_etap/1_filtry_konwolucyjne) z III Olimpiady Sztucznej Inteligencji, rozwiązane w całości w języku [Sowa](https://github.com/sowalang/sowa): bez PyTorcha, numpy i kodu w Ruście. Obrazy zostały uszkodzone, a program szuka dwóch filtrów 9 × 9:

- Część 1: filtr, który naprawia uszkodzony obraz.
- Część 2: filtr, który naprawia obraz uszkodzony, pomniejszony i z powrotem powiększony.

| | Przed filtrem | Po filtrze | Oryginał |
|---|---|---|---|
| Część 1 | ![uszkodzone zdjęcie gór](assets/damaged_before.png) | ![to samo zdjęcie po filtrze](assets/damaged_after.png) | ![oryginalne zdjęcie](assets/original.png) |
| Część 2 | ![uszkodzone, powiększone zdjęcie gór](assets/small_before.png) | ![to samo zdjęcie po filtrze](assets/small_after.png) | ![oryginalne zdjęcie](assets/original.png) |

Wynik na wszystkich danych zadania:

```
$ sowa run --release image_filters -- data
Część 1, uszkodzone obrazy: błąd 0.007362, 70 na 70 punktów
Część 2, powiększone obrazy: błąd 0.035145, 30 na 30 punktów
Razem: 100 na 100 punktów. Filtry i obrazy są w results/.
```

Filtrów szuka na 150 obrazach, a błąd i punkty liczy na 50 innych. Funkcja oceny z notatnika zadania daje dla zapisanych filtrów ten sam błąd i te same punkty. Na Apple M3 Ultra trwa to ok. 3 s, a na jednym rdzeniu 14 s.

Zamiast uczyć filtr krok po kroku, program układa 81 równań i rozwiązuje je raz. Dlaczego to najlepszy możliwy filtr, mówi [method.md](docs/method.md).

- [src/main.sowa](src/main.sowa): specyfikacja programu: części zadania, progi punktów i czytanie danych.
- [src/kernels.sowa](src/kernels.sowa): szukanie filtra, jego użycie i błąd.
- [src/pictures.sowa](src/pictures.sowa): obrazy PPM, kolory i powiększanie.
- [impl/](impl/): kod.
- [tests/](tests/): dalsze testy, także całego programu na małych obrazach z szumu.
- [sowa.toml](sowa.toml): `[libraries]` podaje adres, wersję, commit i hash biblioteki [soai](https://github.com/sowalang/soai), która liczy na tablicach. Ona też jest w Sowie, a jej źródła pobierają się same przy pierwszym uruchomieniu.

## Uruchomienie

Potrzebny jest [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md).

Mała próbka danych jest w [sample/](sample/), więc program działa od razu po sklonowaniu. Ma 4 obrazy do szukania filtrów i 2 do oceny:

```
$ sowa run --release image_filters -- sample
Część 1, uszkodzone obrazy: błąd 0.007544, 70 na 70 punktów
Część 2, powiększone obrazy: błąd 0.038026, 25 na 30 punktów
Razem: 95 na 100 punktów. Filtry i obrazy są w results/.
```

To nie jest wynik zadania, bo ocena na dwóch obrazach zależy od tego, które to obrazy. Te dwa mają błąd zbliżony do średniego.

Wszystkich danych, czyli 600 plików i 87 MB, nie ma w repozytorium. Plik `train_val.npz` pobiera notatnik zadania. Sowa nie czyta formatu `.npz`, więc obrazy trzeba raz zapisać jako PPM. Zapisz ten fragment jako `to_ppm.py` i uruchom `python to_ppm.py train_val.npz image_filters/data`:

```python
import pathlib, sys, numpy

data = numpy.load(sys.argv[1], allow_pickle=True)
names = {"original": "image_original", "damaged": "image_corrupted", "small": "image_corrupted_downsampled"}
for folder, key in (("train", "train_ds"), ("val", "val_ds")):
    out = pathlib.Path(sys.argv[2], folder)
    out.mkdir(parents=True, exist_ok=True)
    for i, item in enumerate(data[key].tolist()):
        for name, field in names.items():
            pixels = item[field].transpose(1, 2, 0)
            header = f"P6\n{pixels.shape[1]} {pixels.shape[0]}\n255\n".encode()
            (out / f"{i:03}_{name}.ppm").write_bytes(header + pixels.tobytes())
```

`allow_pickle=True` pozwala plikowi uruchomić własny kod, więc używaj tylko pliku od organizatorów.

## Sprawdzenie

```sh
sowa check image_filters
sowa test image_filters
```

## Licencja

- Kod: [MIT](../LICENSE).
- Zdjęcia w [assets/](assets/) i [sample/](sample/): organizatorzy olimpiady [zebrali je](https://github.com/OlimpiadaAI/III-OlimpiadaAI#licencje) z [Unsplash](https://unsplash.com/), na [licencji Unsplash](https://unsplash.com/license), a potem uszkodzili i pomniejszyli. Autorów zdjęć nie podali.
- Treść zadania: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Nie ma jej w tym repozytorium.
