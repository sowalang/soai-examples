# soai

Biblioteka do AI w języku [Sowa](https://github.com/sowalang/sowa), w całości w Sowie, bez kodu w Ruście. Na razie liczy na tablicach liczb: dodawanie, błąd średniokwadratowy, filtry obrazu i układy równań. Sieci neuronowych i liczenia gradientów jeszcze nie ma.

**Wersje 0.x są próbne.** Biblioteki używa na razie jeden program, a funkcje i typy mogą się zmienić w każdej wersji.

```sh
sowa add https://github.com/sowalang/soai
```

```
a = soai.Table(rows: 2, cols: 2, values: [1, 1, 1, -1])
soai.solve(a, [10, 4])           // [7, 3]
soai.add(a, a).values            // [2, 2, 2, -2]
soai.pad_edges(a, 1).rows        // 4
```

Wszystko, co biblioteka udostępnia, stoi w [src/soai.sowa](src/soai.sowa). Kod jest w [impl/](impl/), a dalsze testy w [tests/](tests/).

- Tablica ma wiersze i kolumny, a liczby to `Float`. Tablic o trzech i więcej wymiarach nie ma.
- Rozmiary są w typach: `add` nie przyjmie tablic o różnych rozmiarach, a typ wyniku mówi, jaki on ma rozmiar.
- `solve` oddaje `NoSingleSolution`, gdy układ nie ma dokładnie jednego rozwiązania.
- `window_products` liczy sumy przez dodawanie i odejmowanie brzegów. Dla liczb całkowitych, np. jasności od 0 do 255, wynik jest dokładny, a dla ułamków ma mały błąd zaokrągleń.
- Są tylko funkcje potrzebne w przykładach. Programy, które używają biblioteki, są w [soai-examples](https://github.com/sowalang/soai-examples).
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
