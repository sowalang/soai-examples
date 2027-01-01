# hidden_categories

Zadanie [„Ukryte Kategorie”](https://github.com/OlimpiadaAI/III-OlimpiadaAI/tree/main/3_etap/ukryte_kategorie) z III Olimpiady Sztucznej Inteligencji, rozwiązane w całości w języku [Sowa](https://github.com/sowalang/sowa): bez scikit-learn, numpy i kodu w Ruście. Sklep zna każdy produkt tylko z 256 liczb, tak zwanego osadzenia, które wynika z tego, co ludzie klikają i kupują. Program na tej podstawie dopisuje produktom kategorie.

Wynik na 2603 produktach walidacyjnych z zadania:

```
$ sowa run --release hidden_categories -- data
Średnia część wspólna: 0.4972, 100 na 100 punktów. Odpowiedzi są w results/answers.json.
```

Część wspólna to liczba kategorii, które są i w odpowiedzi, i w prawdziwej liście, podzielona przez liczbę tych, które są w którejkolwiek z nich. Komplet punktów jest od 0,46. Wzór z zadania policzony w Pythonie dla zapisanych odpowiedzi daje 0,49718.

Dwa ustawienia, czyli 20 podobnych produktów i to, jak mocno liczy się podobieństwo, były dobierane na zbiorze walidacyjnym. Na nowych danych wynik może więc być trochę niższy. Zbioru testowego organizatorzy nie udostępniają.

Zadanie daje 5 minut bez karty graficznej. Na Apple M3 Ultra trwa to 0,8 s, a na jednym rdzeniu około 6 s.

Program szuka w zbiorze treningowym produktów podobnych do nowego i wybiera kategorie, które najlepiej pasują do ich kategorii. Jak to działa, mówi [method.md](docs/method.md).

- [src/main.sowa](src/main.sowa): specyfikacja programu: dane i punkty.
- [src/categories.sowa](src/categories.sowa): część wspólna i wybór kategorii.
- [impl/](impl/): kod.
- [tests/](tests/): dalsze testy, także całego programu na małych danych.
- [sowa.toml](sowa.toml): `[libraries]` podaje adres, wersję, commit i hash biblioteki [soai](https://github.com/sowalang/soai), z której są szukanie podobnych wierszy i czytanie `.npy`. Ona też jest w Sowie, a jej źródła pobierają się same przy pierwszym uruchomieniu.

## Uruchomienie

Potrzebny jest [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md).

W [sample/](sample/) jest mały sklep: 300 znanych produktów i 60 nowych. Nie pochodzi z zadania, powstał dla tego repozytorium, więc program działa od razu po sklonowaniu.

```
$ sowa run --release hidden_categories -- sample
Średnia część wspólna: 0.9136, 100 na 100 punktów. Odpowiedzi są w results/answers.json.
```

Danych z zadania nie ma w repozytorium. Cztery pliki, `train_embeddings.npy`, `train_categories.json`, `val_embeddings.npy` i `val_categories.json`, leżą w katalogu `data` [zadania](https://github.com/OlimpiadaAI/III-OlimpiadaAI/tree/main/3_etap/ukryte_kategorie). Zapisz je w `hidden_categories/data/`.

## Sprawdzenie

```sh
sowa check hidden_categories
sowa test hidden_categories
```

## Licencja

- Kod oraz dane w [sample/](sample/): [MIT](../LICENSE).
- Treść zadania: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Nie ma jej w tym repozytorium.
