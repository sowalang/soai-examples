# matrix

Biblioteka w języku [Sowa](https://github.com/sowalang/sowa) do liczenia na tablicach liczb: dodawanie, błąd średniokwadratowy, filtry obrazu i układy równań. Jest w całości w Sowie, bez kodu w Ruście.

```sh
sowa add https://github.com/sowalang/matrix
```

```
a = matrix.Table(rows: 2, cols: 2, values: [1, 1, 1, -1])
matrix.solve(a, [10, 4])           // [7, 3]
matrix.add(a, a).values            // [2, 2, 2, -2]
matrix.pad_edges(a, 1).rows        // 4
```

Wszystko, co biblioteka udostępnia, stoi w [src/matrix.sowa](src/matrix.sowa). Kod jest w [impl/](impl/), a dalsze testy w [tests/](tests/).

- Tablica ma wiersze i kolumny, a liczby to `Float`. Tablic o trzech i więcej wymiarach nie ma.
- Rozmiary są w typach: `add` nie przyjmie tablic o różnych rozmiarach, a typ wyniku mówi, jaki on ma rozmiar.
- `solve` oddaje `NoSingleSolution`, gdy układ nie ma dokładnie jednego rozwiązania.
- `window_products` liczy sumy przez dodawanie i odejmowanie brzegów. Dla liczb całkowitych, np. jasności od 0 do 255, wynik jest dokładny, a dla ułamków ma mały błąd zaokrągleń.
- Są tylko funkcje potrzebne w programie [image_filters](https://github.com/sowalang/image_filters), który pokazuje całą bibliotekę w użyciu.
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
