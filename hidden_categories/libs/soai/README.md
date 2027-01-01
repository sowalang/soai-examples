# soai

Biblioteka do AI w języku [Sowa](https://github.com/sowalang/sowa), w całości w Sowie, bez kodu w Ruście i bez Pythona.

**Wersje 0.x są próbne.** Funkcje i typy mogą się zmienić w każdej wersji.

```sh
sowa add https://github.com/sowalang/soai
```

```
a = soai.Table(rows: 2, cols: 2, values: [1, 1, 1, -1])
soai.solve(a, [10, 4])           // [7, 3]
soai.add(a, a).values            // [2, 2, 2, -2]
soai.pad_edges(a, 1).rows        // 4
```

Las losowy uczy się na czterech przykładach i odpowiada na dwa nowe:

```
points = soai.Table(rows: 4, cols: 1, values: [1, 2, 8, 9])
plan = soai.ForestPlan(trees: 9, depth: 2, min_rows: 1, seed: 1)
forest = soai.grow_forest(points, [5, 5, 7, 7], plan)
soai.vote(forest, soai.Table(rows: 2, cols: 1, values: [0, 10]))   // [5, 7]
```

## Co umie

| Do czego | Funkcje |
|---|---|
| Sieć neuronowa | `new_network`, `train`, `predict`, `prune` |
| Las losowy | `grow_forest`, `vote` |
| Podobne wiersze | `nearest_rows` |
| Ocena odpowiedzi | `accuracy`, `balanced_accuracy`, `mean_square_error` |
| Pliki z Pythona | `read_npy`, `read_npz`, `write_npy` |
| Filtry obrazu | `pad_edges`, `correlate`, `window_products` |
| Tablice i liczby | `row`, `add`, `solve`, `exp`, `sigmoid` |

Dokładne opisy i przykłady stoją w [src/soai.sowa](src/soai.sowa). Kod jest w [impl/](impl/), a dalsze testy w [tests/](tests/).

- Tablica ma wiersze i kolumny, a liczby to `Float`. Tablic o trzech i więcej wymiarach nie ma.
- Rozmiary są w typach: `add` nie przyjmie tablic o różnych rozmiarach, a typ wyniku mówi, jaki on ma rozmiar.
- `solve` oddaje `NoSingleSolution`, gdy układ nie ma dokładnie jednego rozwiązania.
- `window_products` liczy sumy przez dodawanie i odejmowanie brzegów. Dla liczb całkowitych, np. jasności od 0 do 255, wynik jest dokładny, a dla ułamków ma mały błąd zaokrągleń.
- Sieć ma jedną warstwę ukrytą z sigmoidą i zgaduje liczby, a nie klasy. Uczy się metodą Adam, na jednym rdzeniu procesora i bez karty graficznej.
- Losowanie zależy od podanego `seed`, więc ten sam program daje zawsze ten sam las i tę samą sieć.
- `nearest_rows` porównuje każde zapytanie ze wszystkimi wierszami, bez przybliżeń. Zapytania liczy równolegle.
- `read_npy` i `read_npz` nie czytają plików z `numpy.savez_compressed`, tablic zapisanych kolumnami, liczb `float16`, napisów, NaN ani nieskończoności. Mówią wtedy, co jest nie tak, przez `NotSupported`. `write_npy` zapisuje `float64`.
- Funkcje powstają przy rozwiązywaniu kolejnych zadań z olimpiad AI. Programy, które ich używają, są w [soai-examples](https://github.com/sowalang/soai-examples).
- Biblioteka ma same czyste funkcje. Nie czyta plików i nie łączy się z siecią.

## Zmiany w bibliotece

```sh
sowa check
sowa test
sowa review --base main
```

Wynik tych poleceń wklej do opisu PR. Resztę opisu, czyli co ma przejrzeć człowiek, tłumaczy [Opis PR w Sowie](https://github.com/sowalang/sowa/blob/main/docs/pull-requests.md).

Wersja to tag `vX.Y.Z`. Wydanego tagu się nie przesuwa: programy mają w `sowa.toml` hash plików i odrzucą inną treść. Poprawka to zawsze nowa wersja.

## Licencja

[MIT](LICENSE)
