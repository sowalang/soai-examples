# network_pruning

Zadanie [„Pruning”](https://github.com/OlimpiadaAI/I-OlimpiadaAI/tree/main/first_stage/pruning) z I Olimpiady Sztucznej Inteligencji, rozwiązane w całości w języku [Sowa](https://github.com/sowalang/sowa): bez PyTorcha, numpy i kodu w Ruście. Sieć neuronowa ma ze 128 liczb zgadnąć 10 innych, a jak najwięcej jej wag ma być zerami. Sieć uczy się w samej Sowie.

Wynik na zbiorze walidacyjnym z zadania:

```
$ sowa run --release network_pruning -- data
Błąd średniokwadratowy: 13.53
Zera wśród wag: 99.79%
Wynik: 0.9767, 1.5 na 1.5 punktu. Wagi są w results/.
```

Z 142 346 wag zostało 300. Komplet punktów jest za wynik od 0,95. Te same wagi wczytane do numpy dają wynik 0,97667. Dla czterech innych ziaren losowania, sprawdzonych osobno, wynosi on od 0,978 do 0,987. Zbioru testowego organizatorzy nie udostępniają.

**Program nie przycina gotowej dużej sieci.** Zadanie wymaga 1024 neuronów w warstwie ukrytej, a do tych danych wystarcza 16. Program uczy więc i przycina sieć z 16 neuronami, a na końcu dokłada 1008 neuronów z samymi zerami. Wynik jest siecią o rozmiarze z zadania i liczy to samo.

Zadanie daje 5 minut z kartą graficzną. Na Apple M3 Ultra trwa to około 4 s, na jednym rdzeniu procesora i bez karty graficznej.

Jak program wybiera wagi, mówi [method.md](docs/method.md).

- [src/main.sowa](src/main.sowa): specyfikacja programu: dane, wynik i punkty.
- [src/pruning.sowa](src/pruning.sowa): uczenie, przycinanie i dokładanie neuronów.
- [impl/](impl/): kod.
- [tests/](tests/): dalsze testy, także całego programu na małych danych.
- [sowa.toml](sowa.toml): `[libraries]` podaje adres, wersję, commit i hash biblioteki [soai](https://github.com/sowalang/soai), z której są sieć, jej uczenie i przycinanie oraz pliki `.npy`. Ona też jest w Sowie, a jej źródła pobierają się same przy pierwszym uruchomieniu.

## Uruchomienie

Potrzebny jest [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md).

W [sample/](sample/) jest mniejsze zadanie: 32 liczby na wejściu, 3 do zgadnięcia, 1500 wierszy do nauki i 300 do sprawdzenia. Powstało dla tego repozytorium, więc program działa od razu po sklonowaniu.

```
$ sowa run --release network_pruning -- sample
Błąd średniokwadratowy: 68.94
Zera wśród wag: 99.19%
Wynik: 0.8874, 1.39 na 1.5 punktu. Wagi są w results/.
```

Danych z zadania nie ma w repozytorium. Katalogi `train_data` i `valid_data` leżą w [katalogu zadania](https://github.com/OlimpiadaAI/I-OlimpiadaAI/tree/main/first_stage/pruning). Zapisz oba w `network_pruning/data/`.

Zadanie chce wag w pliku `model_parameters.pkl`, a to format Pythona. Program zapisuje cztery pliki `.npy`, które wczytuje `numpy.load`. Wagi warstw mają w nich takie wymiary jak w PyTorchu: 1024 na 128 i 10 na 1024. Bias to w PyTorchu lista, a w pliku jedna kolumna, więc trzeba go jeszcze spłaszczyć przez `.ravel()`.

## Sprawdzenie

```sh
sowa check network_pruning
sowa test network_pruning
```

## Licencja

- Kod oraz dane w [sample/](sample/): [MIT](../LICENSE).
- Treść zadania: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Nie ma jej w tym repozytorium.
